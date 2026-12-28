import Lean
import Lean.Data.Json

namespace LeanAv

open Lean

structure AvProofEnvelope where
  axioms       : List String
  dependencies : List String
  kernel_check : String
  schema       : String := "archi-vectors/lean-proof/1"
  source_file  : String
  source_sha256 : String
  statement    : String
  theoremName  : String
  toolchain    : String

def stripRootPrefix (n : Name) : String :=
  let s := n.toString
  if s.startsWith "_root_." then (s.drop 7).toString else s

def sortStrings (xs : List String) : List String :=
  xs.toArray.qsort (· < ·) |>.toList

/-- Canonical JSON with ASCII keys in lexicographical (RFC 8785 JCS) order. -/
def AvProofEnvelope.toCanonicalJson (e : AvProofEnvelope) : Json :=
  Json.mkObj [
    ("axioms",       Json.arr (sortStrings e.axioms |>.map Json.str |>.toArray)),
    ("dependencies", Json.arr (sortStrings e.dependencies |>.map Json.str |>.toArray)),
    ("kernel_check", Json.str e.kernel_check),
    ("schema",       Json.str e.schema),
    ("source_file",  Json.str e.source_file),
    ("source_sha256", Json.str e.source_sha256),
    ("statement",    Json.str e.statement),
    ("theorem",      Json.str e.theoremName),
    ("toolchain",    Json.str e.toolchain)
  ]

def collectNormalizedAxioms (env : Environment) (decl : Name) : IO (Except String (List String)) := do
  let ctx : Core.Context := { fileName := "<lean-av>", fileMap := default }
  let (axArr, _) ← Core.CoreM.toIO (Lean.collectAxioms decl) ctx { env := env }
  let names := axArr.toList.map stripRootPrefix
  if names.any (· == "sorryAx") then
    return .error s!"HALT: {decl} depends on sorryAx"
  return .ok (sortStrings names)

def directImports (env : Environment) : List String :=
  let imps := env.header.imports.toList.map (fun imp => imp.module.toString)
  sortStrings imps

def renderStatement (env : Environment) (decl : Name) : IO String := do
  let some cinfo := env.find? decl
    | throw <| IO.userError s!"HALT: declaration not found: {decl}"
  let ctx : Core.Context := { fileName := "<lean-av>", fileMap := default }
  let (stx, _) ← (Meta.MetaM.run' (PrettyPrinter.ppExpr cinfo.type)).toIO ctx { env := env }
  return toString stx

structure AvMirReceipt where
  flags            : List String
  kernel_check     : String
  mir_sha256       : String
  oracle           : String := "SA-11"
  oracle_rationale : String
  schema           : String := "archi-vectors/mir-receipt/1"
  source_sha256    : String
  target_triple    : String
  layout_sha256    : String
  toolchain        : String

def AvMirReceipt.toCanonicalJson (r : AvMirReceipt) : Json :=
  Json.mkObj [
    ("flags",            Json.arr (sortStrings r.flags |>.map Json.str |>.toArray)),
    ("kernel_check",     Json.str r.kernel_check),
    ("mir_sha256",       Json.str r.mir_sha256),
    ("oracle",           Json.str r.oracle),
    ("oracle_rationale", Json.str r.oracle_rationale),
    ("schema",           Json.str r.schema),
    ("source_sha256",    Json.str r.source_sha256),
    ("target_layout",    Json.mkObj [
      ("layout_sha256", Json.str r.layout_sha256),
      ("target_triple", Json.str r.target_triple)
    ]),
    ("toolchain",        Json.str r.toolchain)
  ]

end LeanAv
