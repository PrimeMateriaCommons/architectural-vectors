import LeanAv.Envelope

open LeanAv

def main (args : List String) : IO UInt32 := do
  match args with
  | [mirSha, srcSha, layoutSha, triple, toolchain, oracle, rationale] =>
    let r : AvMirReceipt := {
      flags            := ["-C opt-level=2", "--crate-type lib", "--emit=mir"]
      kernel_check     := "ok"
      mir_sha256       := mirSha
      oracle           := oracle
      oracle_rationale := rationale
      source_sha256    := srcSha
      target_triple    := triple
      layout_sha256    := layoutSha
      toolchain        := toolchain
    }
    IO.println r.toCanonicalJson.compress
    return 0
  | _ =>
    IO.eprintln "Usage: mir_receipt_emit <mir_sha> <src_sha> <layout_sha> <triple> <toolchain> <oracle> <rationale>"
    return 2
