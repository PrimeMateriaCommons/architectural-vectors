{
  "bundle": {
    "_type": "https://in-toto.io/Statement/v1",
    "subject": [
      {
        "name": "av-toolchain-governance",
        "digest": {
          "sha256": "52b40648aa6c47f8d9100a999f4d98e1ece92dcbf00f8d46802a6af758953ea7"
        }
      }
    ],
    "predicateType": "https://av/governance/v1",
    "predicate": {
      "governance_agenda": {
        "key_rotation": {
          "policy": "ML-DSA-87 keys rotate annually or upon compromise.",
          "mechanism": "The new public key must be signed by the old private key (cross-signing) and appended as S9.1. Consumers trust the chain, not just the leaf.",
          "revocation": "Revoked keys are recorded in a local Tombstone contract."
        },
        "stability_transition": {
          "current": "0.1.0-pre-release",
          "target": "1.0.0-stable",
          "criteria": [
            "No CRITICAL residuals in the S7 register.",
            "Layer B (Nix) must be executed, not residualized.",
            "S6-3 (ALP mock_manifest) must be replaced with live_qpu.",
            "Three consecutive successful S3 hermetic rebuilds over 30 days."
          ]
        },
        "residual_cadence": {
          "policy": "Review S7 residual register on every minor version bump or every 90 days.",
          "required_action": "Residuals older than 180 days must either be CLOSED or escalate to a formal architectural blocker."
        },
        "maintenance_triggers": {
          "unresidualize_layer_b": "When host has Nix installed and flake.nix is authored, run S3 Layer B and update S7.",
          "unresidualize_s6_3": "When QPU hardware is available, generate Q-SQD block and re-run S6 with live_qpu.",
          "cve_response": "If a critical CVE is found in rustc, lean, or ML-DSA libraries, the current sealed state is marked DEPRECATED and a new S0-S8 chain is generated."
        }
      },
      "next_evaluation_gate": "Supply of Phase 7 package + external chain evaluation."
    }
  },
  "signature": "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"
}
