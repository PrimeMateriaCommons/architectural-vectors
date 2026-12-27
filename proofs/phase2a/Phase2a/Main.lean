import Phase2a.Spec
import Phase2a.Vectors

open Phase2a

def ratToFloatStr (r : Rat) : String :=
  let scaled := (r * 1000000000).floor
  s!"{scaled}"

def main : IO Unit := do
  for (phases, edges, omega) in testVectors do
    let (coh, tot) := coherentEdgeCount phases edges
    let cf := coherenceFraction coh tot
    let d := diamRat phases
    let m := meanPhase phases
    let c := contractFactor m phases
    let locked := edgeLockedList omega edges
    let lockedStr := String.intercalate "," (locked.map fun b => if b then "true" else "false")
    IO.println s!"{ratToFloatStr cf}|{ratToFloatStr c}|{ratToFloatStr d}|[{lockedStr}]"
