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
- Clean-clone build: `npm ci` (installs `typescript`/`@types/node` as devDependencies) then `npm run build`. No parent-repo dependency.
- Deploy runbook: `git pull` → `npm ci --omit=dev` → `REGISTRY_ROOT=<dir> node dist/main.js` (no `tsc` on host). Populate `objects/` via `scripts/registry-populate.sh` (deterministic copy of seed-manifest/.sha256/.kappa/proofs.av/mir.av manifests/keys). Verify: `/v1/health` `objects_indexed > 0` + `chain_verdict: NOT_EVALUATED`; `/v1/index` hashes resolve via `/v1/uor/`. Record host node/openssl versions + `REGISTRY_ROOT` layout in PLAN.
- Drift check (CI/preflight): `npm run build && git diff --exit-code -- dist` fails if committed `dist/` != fresh build.
