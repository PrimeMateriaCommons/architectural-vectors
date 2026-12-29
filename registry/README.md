# av-registry — read-only content-addressed mirror

NOT a trust root. Serves committed bytes keyed by hash; client verifies `sha256(bytes) == path`.

## Endpoints
- `GET /v1/health` → `{status, version, chain_verdict: "NOT_EVALUATED"}`
- `GET /v1/uor/{sha256}` → raw bytes; `Cache-Control: immutable`; 404 fail-closed for unknown hash; `Digest: sha-256=...`
- `POST /v1/verify` → `{uor_addr}` or `{uor_addr, signature, key_id}`; recomputes hash; signature verify optional (host OpenSSL may lack ML-DSA)

## Design rules
1. Content-addressed URLs are the verification contract. Client checks `sha256(bytes) == path` itself.
2. Signature verification is optional server-side (host `openssl` may lack ML-DSA). Hash integrity is the hard dependency.
3. Read-only first: state = committed repo state. Updates via commit + redeploy.
4. No 1.5G adapter trees on shared host; `/v1/uor/{sha256}` returns 404/redirect for externally hosted hashes.
