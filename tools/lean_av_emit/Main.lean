import Lean
import LeanAv
import Phase2a.Spec
import KuramotoLean.Kuramoto

open Lean LeanAv

def emitOne (env : Environment) (toolchain sourceFile sourceSha : String) (decl : Name) : IO UInt32 := do
  match ← collectNormalizedAxioms env decl with
  | .error msg =>
    IO.eprintln msg
    return 1
  | .ok axs =>
    let stmt ← renderStatement env decl
    let envObj : AvProofEnvelope := {
      axioms        := axs
      dependencies  := directImports env
      kernel_check  := "ok"
      source_file   := sourceFile
      source_sha256 := sourceSha
      statement     := stmt
      theoremName   := decl.toString
      toolchain     := toolchain
    }
    IO.println envObj.toCanonicalJson.compress
    return 0

def main (args : List String) : IO UInt32 := do
  if args.isEmpty then
    IO.eprintln "Usage: lean_av_emit <toolchain> <source_file> <source_sha256> <theorem>..."
    return 2
  let toolchain :: sourceFile :: sourceSha :: theorems := args
    | do IO.eprintln "Usage: lean_av_emit <toolchain> <source_file> <source_sha256> <theorem>..."; return 2
  initSearchPath (← findSysroot)
  let env ← importModules #[{ module := `Phase2a.Spec }, { module := `KuramotoLean.Kuramoto }] {}
  for thm in theorems do
    let rc ← emitOne env toolchain sourceFile sourceSha thm.toName
    if rc != 0 then return rc
  return 0
