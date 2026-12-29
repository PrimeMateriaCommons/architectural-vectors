# av/domain/1 contract — sovereign .av domain record

**Schema**: `schemas/domain-av.schema.json` (`av/domain/1`).
**Interface of record**: `docs/prime-server-interface.txt` (HTTP `GET /av/manifest?domain=` on `127.0.0.1:8443` TLS; DNS shim `*.av → 127.0.0.1` on `127.0.0.1:5354`, no port `:53`, no `GET /resolve`).

## Record fields

| Field | Kind | Constraint |
|---|---|---|
| `spec` | required | const `av/domain/1` |
| `fqdn` | required | `*.av`; pattern `^(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+av$` |
| `uor_addr` | required | `sha256:` + 64 hex; content hash of the served artifact |
| `status` | required | `active` / `revoked` / `rotating` |
| `route` | required | `{adapter: "node.av" \| "prime-server" \| "c.av", path?: string}` |
| `cert_fingerprint` | optional | `sha256:` + 64 hex; TLS leaf fingerprint |
| `revoked_at` | optional | RFC 3339 date-time; set when `status: revoked` |
| `redirect` | optional | `string \| null`; tinyurl target when `status: active` |
| `source` | optional | relative path to the `.md` source (two-way bind) |
| `kappa` | optional | derived from `uor_addr`, manifest-only elsewhere |

## Resolution check (fail-closed read)

A `verify-domain` subcommand (or `phase6`-style composite check) resolves a record as:

1. Load record → validate against `av/domain/1` schema (fail closed on schema error).
2. Read `uor_addr` → fetch artifact at that content address.
3. Compute `sha256(artifact bytes)`; must equal the hex suffix of `uor_addr`.
4. Missing field or hash mismatch → **HALT** (exit 1).

Revocation: set `status: revoked` (+ optional `revoked_at`); resolvers return not-found.
Rotation: publish new record with new `uor_addr`; mark old `status: rotating`.

## TLS decision

Default: **prime-server terminates TLS** for all names (current source: `PRIME_TLS=true` on `:8443`, mTLS on sensitive routes). `cert_fingerprint` is optional per-record; when prime-server is the sole terminator, a manifest-level `terminating_cert` fallback covers all records, and per-record `cert_fingerprint` is only needed for non-prime terminators (`node.av` on loopback HTTP uses none). Residual: local-CA distribution to clients (keychain / `update-ca-certificates`) — not yet implemented.

## Opt-in resolution (README/ADR paragraph)

`.av` is resolved **only** by clients explicitly pointed at prime-server — either the DNS stub (`127.0.0.1:5354` via `/etc/resolver/av` or systemd-resolved `~av`) or the HTTP manifest endpoint. Default OS resolvers do **not** know `.av`; no public resolver is configured. This is opt-in: installing prime-server's CA + pointing the resolver at `127.0.0.1:5354` is a deliberate client action, not a system default.

## Route adapter semantics

| adapter | resolution path | notes |
|---|---|---|
| `prime-server` | `GET /av/manifest?domain=<fqdn>` | current source; TLS+mTLS |
| `node.av` | Node runtime `dist/server.js` | loopback HTTP, no cert |
| `c.av` | C adapter (`cc`-based) | no TLS in current tree |

## Example

See `domain.av/example.av` — validates against `av/domain/1`, route `prime-server`, `status: active`.
