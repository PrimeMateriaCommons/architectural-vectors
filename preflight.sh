#!/usr/bin/env bash
set -euo pipefail

# ADR-0069 exit codes: 0 = ACCEPT, 1 = HALT (missing/broken prerequisite), 2 = usage

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ARCHI_ROOT="${ARCHI_VECTORS_ROOT:-$(cd "$SCRIPT_DIR/../.." && pwd)}"
RUST_AV_ROOT="${RUST_AV_ROOT:-$ARCHI_ROOT/apps/rust-av}"
TARGET="$SCRIPT_DIR/rust-main"
PHASE="all"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --phase)
      [[ $# -ge 2 ]] || { echo "Usage: $0 [--phase 0|1|2a|2b|3|4|5|all]" >&2; exit 2; }
      PHASE="$2"
      shift 2
      ;;
    -h|--help)
      echo "Usage: $0 [--phase 0|1|2a|2b|3|4|5|all]"
      exit 0
      ;;
    *)
      echo "Unknown argument: $1" >&2
      exit 2
      ;;
  esac
done

case "$PHASE" in
  0|1|2a|2b|3|4|5|all) ;;
  *) echo "Invalid phase: $PHASE" >&2; exit 2 ;;
esac

FAIL=0
check_cmd() {
  local cmd="$1" req="$2"
  if command -v "$cmd" >/dev/null 2>&1; then
    echo "OK: $cmd -> $(command -v "$cmd")"
  elif [[ "$req" == "required" ]]; then
    echo "MISSING (HALT): $cmd"
    FAIL=1
  else
    echo "WARN: $cmd not found"
  fi
}

check_path() {
  local p="$1" req="$2"
  if [[ -e "$p" ]]; then
    echo "OK: $p"
  elif [[ "$req" == "required" ]]; then
    echo "MISSING (HALT): $p"
    FAIL=1
  else
    echo "WARN: $p not found"
  fi
}

echo "=== Preflight Checklist (phase=$PHASE) ==="
check_cmd rustc required
check_cmd cargo required
check_cmd python3 required
check_cmd sha256sum required

check_path "$TARGET/Cargo.toml" required
check_path "$TARGET/compiler" required
check_path "$SCRIPT_DIR/copy-machine/Cargo.toml" required

if [[ "$PHASE" == "0" || "$PHASE" == "all" ]]; then
  check_path "$ARCHI_ROOT/library/crates/av-scan/Cargo.toml" required
fi

if [[ "$PHASE" == "1" || "$PHASE" == "2a" || "$PHASE" == "all" ]]; then
  check_cmd elan required
  check_cmd lake required
  if command -v elan >/dev/null 2>&1; then
    echo "INFO: $(elan --version)"
  fi
  if command -v lake >/dev/null 2>&1; then
    echo "INFO: $(lake --version)"
  fi
fi

if [[ "$PHASE" == "1" || "$PHASE" == "all" ]]; then
  if ! python3 "$SCRIPT_DIR/guardrails/validate_mapping_table.py" "$SCRIPT_DIR/guardrails/control-mapping-table.json"; then
    FAIL=1
  fi
fi

if [[ "$PHASE" == "2a" || "$PHASE" == "2b" || "$PHASE" == "all" ]]; then
  check_path "$ARCHI_ROOT/library/KuramotoLean" required
fi

if [[ "$PHASE" == "2b" || "$PHASE" == "all" ]]; then
  check_cmd prime-kuramoto optional
  if command -v prime-kuramoto >/dev/null 2>&1; then
    echo "INFO: $(prime-kuramoto --version 2>&1 | head -n 1)"
  fi
fi

if [[ "$PHASE" == "3" || "$PHASE" == "all" ]]; then
  check_path "$ARCHI_ROOT/library/crates/av-sync/Cargo.toml" required
  check_path "$ARCHI_ROOT/scripts/project_kappa.py" optional
fi

if [[ "$PHASE" == "4" || "$PHASE" == "all" ]]; then
  check_path "$ARCHI_ROOT/keys" required
  check_path "$ARCHI_ROOT/av.lock" optional
  if command -v docker >/dev/null 2>&1; then
    echo "OK: docker -> $(command -v docker)"
  elif command -v podman >/dev/null 2>&1; then
    echo "OK: podman -> $(command -v podman)"
  else
    echo "MISSING (HALT): docker or podman"
    FAIL=1
  fi
  check_cmd cosign optional
fi

if [[ "$PHASE" == "5" || "$PHASE" == "all" ]]; then
  python3 -c "import sys; sys.path.insert(0, '$SCRIPT_DIR/scripts'); import nanda_registry, conformance_nanda_e2e" && echo "OK: nanda_registry + conformance_nanda_e2e importable" || { echo "MISSING (HALT): nanda scripts"; FAIL=1; }
fi

if [[ "$FAIL" -ne 0 ]]; then
  echo "=== Preflight HALT (exit 1) ==="
  exit 1
fi
echo "=== Preflight ACCEPT (exit 0) ==="
