# av-sdk (Receipt-Layer MVP)

`av-sdk` implements the receipt-layer loop:

`author contract (.av) -> render_contract -> sign_receipt -> verify_receipt`

## Signing Algorithms
- **SDK receipts**: **Ed25519** (`sign_receipt` / `verify_receipt`).
- **S5 attestations**: **ML-DSA-87** (post-quantum, `s5-cone-check.sig`).
- **Split**: Different layers, different defaults. SDK receipts use Ed25519 for fast, portable offline verification; the SDK will support ML-DSA-87 for receipts when post-quantum receipt signing is added.

## Canonicalization Bound
`render_contract` serializes `AvContract` deterministically using `BTreeMap<String, String>` for `metadata` and `serde_json::to_vec_pretty` with a trailing newline (`\n`).
- **String-only enforcement**: Enforced at the Rust type level (`String` fields and `BTreeMap<String, String>`); numeric/float values are rejected at deserialization.
- **Relationship to `compute_digest`**: `rendered_sha256` is the **rendered-artifact hash** of this custom pretty-printed canonical form, distinct from `compute_digest` (compact RFC 8785).
- **NFC normalization (declared residual)**: `render_contract` does not normalize Unicode; non-NFC vs. NFC encodings of the same visual key produce different UTF-8 bytes.

## Key Management & Pinning
- **Key format**: Raw 32-byte Ed25519 secret key encoded as lowercase hex (`av-sdk keygen <key.hex>`).
- **Pinning**: Store the trusted 32-byte public key hex in `keys/` or consumer config, and verify with `verify_receipt_pinned(rendered, receipt, pinned_public_key_hex)`.
- **Rotation**: Generate a new key with `av-sdk keygen`, pin the new public key for new receipts, and retain the previous public key for verifying historical receipts.
