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

## Verify verdicts

`POST /v1/verify` with `{uor_addr, signature, pubkey}` returns:

| Field | Values | Meaning |
|---|---|---|
| `hash_ok` | true/false | primary result: sha256(stored) == uor_addr |
| `signature_verdict` | ok / fail / unavailable / not_evaluated | ok=fixed sig verified with pubkey; fail=tampered; no ML-DSA on host or no pubkey given=unavailable; no signature in request=not_evaluated |

Signature verification shells out to `openssl pkeyutl -verify -pubin -inkey <tmppub.pem> -rawin -in <tmpdata> -sigfile <tmpsig>` with a 2s timeout, in a temp dir that is removed only after the callback fires.

## Tests / deploy

- `node --experimental-strip-types --test 'tests/*.test.ts'` (15 tests; needs `dist/` built via `npx tsc`)
- `./scripts/registry-smoke.sh` (11 endpoint checks; needs `dist/` built)
- Deploy: commit `dist/` or build on host (`npm ci` + `npx tsc`); `node dist/main.js` with `REGISTRY_ROOT=/path/to/registry/objects`. Build outputs (`dist/`, `node_modules/`) and the deploy store (`objects/`) are untracked so `av_anchor.py --verify` holds on fresh clones.
- Clean-clone build: `tsc` needs `@types/node` from the parent `registrar/node_modules` (not a submodule). Use `npx tsc -p tsconfig.abs.json` (absolute typeRoots) in a clone, or `npm ci` in `registrar/` first. The committed `dist/` avoids this for deploy.
