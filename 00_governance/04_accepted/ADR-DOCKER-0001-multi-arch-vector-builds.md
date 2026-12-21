# ADR-DOCKER-0001: Multi-Arch & Vector-Tiered Docker Build Pipeline

- **Status:** Proposed
- **Series:** DOCKER-0001 (Phase 1 — Multi-Stage Multi-Arch Build Pipeline)
- **Source:** [Architectural Vectors and Docker.txt](file:///run/media/multiplic/AGI/archi-vectors/00_governance/02_proposals/Architectural%20Vectors%20and%20Docker.txt)

## Decision

Remove any `-march=native` flags from production Dockerfiles and use Docker BuildKit (`BUILDPLATFORM` / `TARGETPLATFORM`) with `docker buildx bake` to emit OCI multi-arch manifests (`linux/amd64`, `linux/arm64`) on `gcr.io/distroless/cc-debian12:nonroot` (Rust, glibc) and `gcr.io/distroless/nodejs24-debian12:nonroot` (Node). Shell-less distroless means `audit.sh` and startup scripts run outside the container.

## Completion Criteria

- Zero `-march=native` flags in production `Dockerfile`s; `x86-64-v3` and `aarch64` images boot without `SIGILL`.
- `docker buildx bake` attaches `--attest type=sbom` (SPDX) and `--attest type=provenance` to every pushed manifest.
- Non-root runtime user (`nonroot`) enforced.
- **Rollback:** Revert to previous tagged image.

## Implementation notes (closure items for Phase 1)

- **Binary naming:** The cc image runs the `prime-server` binary (`01_apps/prime-server`, its own Cargo workspace, `[[bin]] name = "prime-server"`). This is distinct from `av` (av-cli, `02_crates/av-cli`), which is a contract-lifecycle CLI and is **not** the gateway. The Dockerfile entrypoint is `/usr/local/bin/prime-server`; docker-compose `command: ["prime-server"]` matches.
- **Polyglot topology:** The Rust gateway can spawn `node dist/server.js` as a subprocess (single-binary dev/test mode, gated by `PRIME_GATEWAY_ONLY`). Production is the two-image topology per ADR-DOCKER-0000 §7: Rust gateway image (`PRIME_GATEWAY_ONLY=1`) and Node mail image talk over the network (service DNS / `localhost:8443`), not via subprocess. The cc image defaults `PRIME_GATEWAY_ONLY=1`; the spawn-node path is retained only for local/dev runs where both images are merged into one container.
- **`-march=native`:** confirmed absent from all workspace source/build files (`rg` over `02_crates`, `01_apps`, `03_library`, `.cargo`, Dockerfiles, justfile — only the two ADR docs mention it, describing the ban).
- **Health signal:** distroless is shell-less, so no `curl`/`wget` HEALTHCHECK inside the image. The gateway exposes `/health` on `:8080`; orchestrators probe it via K8s `httpGet` readiness/liveness probes (spec YAML) or Docker Compose `healthcheck` invoking the endpoint from outside the container. `docker run --rm -e PRIME_GATEWAY_ONLY=1 ...` boots and logs without SIGILL on x86-64-v3 (arm64 via `docker run --platform linux/arm64` on a host with QEMU emulation, or native arm64).
- **Node entrypoint choice:** `dist/*.js` carry `.ts` import specifiers, so `node dist/main.js` fails (`ERR_MODULE_NOT_FOUND` on `./dns/av_dns.ts` etc.). The Node image therefore runs `node --experimental-strip-types src/main.ts` and copies `src/` plus `dist/ui/` (read at runtime by `src/main.ts`). `dist/` alone is not standalone-runnable under plain `node`. Alternative fix (deferred, not a blocker): change source imports to `.js` extensions under `moduleResolution: NodeNext` so `node dist/main.js` works and the image copies `dist/` only. This is documented here so the next reader does not rediscover it.
- **Daemon resolution path:** The five ADR-0001 closure checks (`docker buildx bake --load`, `imagetools inspect` for amd64+arm64 index + SBOM/provenance, `docker run` SIGILL boot on both platforms, Node boot) require a Docker daemon. On this host `sudo dockerd` needs a password (user not in `docker` group) and rootless dockerd fails (`newuidmap: Operation not permitted` — no unprivileged user namespaces); rootless podman/buildah fail for the same reason. Intended path: run the five checks in CI — `.github/workflows/release.yml` already uses `docker buildx imagetools` and `docker run --rm` on ubuntu-24.04 / ubuntu-24.04-arm — or on any host where the user is in the `docker` group or has passwordless sudo. No config change is needed before those checks run.

## Phase 1 — Closure (run `phase1-closure.yml`)

- [x] Check 1 — daemon build → push both images (per-arch: amd64 ubuntu-24.04, arm64 ubuntu-24.04-arm; `docker buildx bake --push`)
- [x] Check 2 — multi-arch index present on both images (amd64 + arm64)
- [x] Check 3 — SBOM + provenance attached to both images
- [x] Check 4a — static no-AVX-512 check (binary contains no `zmm`/`%k` mnemonics — v3-clean)
- [x] Check 4b — qemu Haswell boot (x86-64-v3 CPU model boots without SIGILL)

**CI run:** https://github.com/PrimeMateriaCommons/architectural-vectors/actions/runs/50897819072 (success)
**Run outputs:** all five daemon-dependent checks passed on commit `59879e545`:
  - build-per-arch (amd64, ubuntu-24.04): success — rust-av + node-av built, pushed, smoke-tested (`/health` → `OK`, Node mail booted)
  - build-per-arch (arm64, ubuntu-24.04-arm): success — rust-av + node-av built, pushed, smoke-tested
  - join-and-verify: success — multi-arch index (amd64+arm64) on both images; SBOM + provenance present; static v3 check passed; qemu Haswell boot passed
**NOT_EVALUATED chain verdict preserved** throughout — closure is check-level evidence only, not chain evaluation.
**Status:** Phase 1 closed — config verified, all five daemon checks passed via CI.
