namespace Guardrails

structure BuildState where
  pinnedDeps       : Bool
  gitAnchored      : Bool
  normalizedPaths  : Bool
  emitOnly         : Bool
  inventoryCount   : Nat
  signedProvenance : Bool
  uorAddrPresent   : Bool
  schemaValidated  : Bool
  offlineBuild     : Bool
  isolatedSigner   : Bool
  sha256Bound      : Bool
  exitCodeFailFast : Bool

def validState (s : BuildState) : Prop :=
  s.pinnedDeps = true ∧
  s.gitAnchored = true ∧
  s.normalizedPaths = true ∧
  s.emitOnly = true ∧
  s.inventoryCount > 0 ∧
  s.signedProvenance = true ∧
  s.uorAddrPresent = true ∧
  s.schemaValidated = true ∧
  s.offlineBuild = true ∧
  s.isolatedSigner = true ∧
  s.sha256Bound = true ∧
  s.exitCodeFailFast = true

theorem PinnedBaseline (s : BuildState) (h : validState s) : s.pinnedDeps = true := h.1
theorem ChangeControl (s : BuildState) (h : validState s) : s.gitAnchored = true := h.2.1
theorem NormalizedPaths (s : BuildState) (h : validState s) : s.normalizedPaths = true := h.2.2.1
theorem LeastFunctionality (s : BuildState) (h : validState s) : s.emitOnly = true := h.2.2.2.1
theorem ComponentInventory (s : BuildState) (h : validState s) : s.inventoryCount > 0 := h.2.2.2.2.1
theorem SignedComponents (s : BuildState) (h : validState s) : s.signedProvenance = true := h.2.2.2.2.2.1
theorem ContentAddressedIntegrity (s : BuildState) (h : validState s) : s.uorAddrPresent = true := h.2.2.2.2.2.2.1
theorem InputValidation (s : BuildState) (h : validState s) : s.schemaValidated = true := h.2.2.2.2.2.2.2.1
theorem DeveloperConfigMgmt (s : BuildState) (h : validState s) : s.pinnedDeps = true := h.1
theorem DevProcessStandards (s : BuildState) (h : validState s) : s.gitAnchored = true := h.2.1
theorem SupplyChainPlan (s : BuildState) (h : validState s) : s.pinnedDeps = true := h.1
theorem SupplyChainProvenance (s : BuildState) (h : validState s) : s.uorAddrPresent = true := h.2.2.2.2.2.2.1
theorem ProvenanceTracking (s : BuildState) (h : validState s) : s.uorAddrPresent = true := h.2.2.2.2.2.2.1
theorem AcquisitionRestrictions (s : BuildState) (h : validState s) : s.pinnedDeps = true := h.1
theorem NoAmbientNetwork (s : BuildState) (h : validState s) : s.offlineBuild = true := h.2.2.2.2.2.2.2.2.1
theorem KeyManagement (s : BuildState) (h : validState s) : s.isolatedSigner = true := h.2.2.2.2.2.2.2.2.2.1
theorem CryptographicProtection (s : BuildState) (h : validState s) : s.sha256Bound = true := h.2.2.2.2.2.2.2.2.2.2.1
theorem AuditEvents (s : BuildState) (h : validState s) : s.exitCodeFailFast = true := h.2.2.2.2.2.2.2.2.2.2.2
theorem AuditContent (s : BuildState) (h : validState s) : s.schemaValidated = true := h.2.2.2.2.2.2.2.1
theorem NonRepudiation (s : BuildState) (h : validState s) : s.signedProvenance = true := h.2.2.2.2.2.1
theorem AuthenticatorMgmt (s : BuildState) (h : validState s) : s.isolatedSigner = true := h.2.2.2.2.2.2.2.2.2.1
theorem StigFailClosed (s : BuildState) (h : validState s) : s.exitCodeFailFast = true := h.2.2.2.2.2.2.2.2.2.2.2

#print axioms PinnedBaseline
#print axioms StigFailClosed

end Guardrails
