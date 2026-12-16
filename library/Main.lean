/-- Entry point for `kuramoto_lean`. The theorem statements live in `KuramotoLean.Kuramoto`. -/

def main : IO Unit := do
  IO.println "kuramoto_lean: locking and non-locking statements type-checked; proofs deferred"
