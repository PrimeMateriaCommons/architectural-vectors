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

## Runtime residuals (evidence, captured 2026-12-29)

The schema + example + negative cases validate offline. The following are **runtime** gaps between "documented interface of record" and "resolution works across restart for a configured client". None blocks the committed state; each names the one piece of new code the domain layer needs.

1. **`AvResolver` is in-memory only; no kappa binding.** `registrar/prime-server/src/runtime/av_resolver.ts:133` — `registry = new Map<string, HoloArtifact>()`. `resolve` (line 145) returns a member or `undefined`; no on-disk lookup, no kappa resolve. `createPrimeServer` (`server.ts:133`) builds a **fresh** `AvResolver` per process; only the `defaultDomain` artifact is registered. Residual: **records do not survive restart**, and the record→`uor_addr`→artifact chain is **enforced at publish time (`/av/register`), not at resolve time** (`/av/manifest` returns the registered artifact verbatim). To close: a startup population step that loads kappa records + manifest into the `AvResolver` map (the one piece of new code the domain layer needs).
2. **DNS shim is not OS-wired.** `av_dns.ts` binds `127.0.0.1:5354` and answers A-loopback (`*.av → 127.0.0.1`), but no `/etc/resolver/av` and no systemd `~av` config exist. Client setup is opt-in and requires the two lines (`nameserver 127.0.0.1` / `port 5354` in `/etc/resolver/av` on macOS) — or record it as a residual. The "clients point at prime-server" instruction is currently concrete only via the HTTP manifest endpoint.
3. **Live `/av/manifest` not exercised.** `docs/prime-server-interface.txt` and the 10 negative cases validate offline; the fail-closed read (record → `uor_addr` → hash match) has **not** run against a live server. When prime-server runs, one command closes it (capture below).
4. **SDK `v1.0.0-rc1` predates the domain layer.** The rc1 tarball (`dist/av-sdk-1.0.0-rc1.tar.gz`, aggregate `6933dc38…`) was cut before `schemas/domain-av.schema.json`, this contract, and the example — rc1's manifest does not include them. Changelog note ("domain.av layer is post-rc1; next rc includes it") or re-cut rc2 after the live-resolve check above.
