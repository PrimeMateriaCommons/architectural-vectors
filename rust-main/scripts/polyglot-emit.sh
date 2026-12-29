#!/usr/bin/env bash
# rust-av polyglot target generation bridge (Phase 2 of RUST_AV_PLAN).
#
# Routes a compiled unit through pirtm-adapters via CLI boundary (separate
# crate; no path dependency). For each target language:
#   1. pirtm-core-verify lowers/validates the PrismΛV core module descriptor
#      via verify_and_lower_module and returns its semantic_hash
#      (contractivity bound < 1.0 enforced). The lowering's output IS the
#      descriptor; it also writes a compiled unit to polyglot_target.
#      `polyglot_target` names where the compiled unit would live; the
#      current pipeline stage produces the descriptor AND the compiled unit.
#   2. T2 tensor-correspondence check: verify computed tensors in compiled unit
#      match the .av manifest tensor block.
#   3. The emitted `.av` manifest (from Phase 1) is registered alongside the
#      polyglot descriptor (provenance linkage).
#
# Usage: polyglot-emit.sh <descriptor.json> <av_manifest.av> <output_dir>
#   descriptor.json  - PrismΛV core module descriptor
#   av_manifest.av   - the Phase 1 .av transport record
#   output_dir       - directory for polyglot outputs
set -euo pipefail
if [ "$#" -lt 3 ]; then
    echo "usage: $0 <descriptor.json> <av_manifest.av> <output_dir>" >&2
    exit 2
fi
DESCRIPTOR="$1"
AV_MANIFEST="$2"
OUT_DIR="$3"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PIRTM_ADAPTERS="${PIRTM_ADAPTERS:-$(realpath "${SCRIPT_DIR}/../../../../pirtm-adapters")}"
CORE_VERIFY="${PIRTM_ADAPTERS}/pirtm_core/target/debug/pirtm-core-verify"

if [ ! -x "$CORE_VERIFY" ]; then
    echo "pirtm-core-verify not found at $CORE_VERIFY; build pirtm_core adapter first" >&2
    exit 3
fi
if [ ! -f "$DESCRIPTOR" ]; then
    echo "descriptor not found: $DESCRIPTOR" >&2
    exit 2
fi
if [ ! -f "$AV_MANIFEST" ]; then
    echo "av manifest not found: $AV_MANIFEST" >&2
    exit 2
fi
mkdir -p "$OUT_DIR"
BASENAME="$(basename "$DESCRIPTOR" .json)"
POLY_OUT="${OUT_DIR}/${BASENAME}.polyglot"
COMPILED_OUT="${OUT_DIR}/${BASENAME}.compiled"

# 0. Verify payload file exists (from .av manifest tensor reference)
# Extract payload path from .av tensors block
PAYLOAD_PATH=$(awk '/^tensors:/{flag=1;next} /^(meta|end):/{flag=0} flag' "$AV_MANIFEST" | head -1 | sed 's/.*: *"\([^"]*\)".*/\1/')
if [ -n "$PAYLOAD_PATH" ] && [ ! -f "$PAYLOAD_PATH" ]; then
    echo "Payload file referenced in .av not found: $PAYLOAD_PATH" >&2
    exit 5
fi

# 1. Lower/validate the PrismΛV core module descriptor via pirtm-core adapter
#    and WRITE the compiled unit to polyglot_target.
"$CORE_VERIFY" "$DESCRIPTOR" --write "$COMPILED_OUT" --av-manifest "$AV_MANIFEST" >/dev/null

# 2. T2 tensor-correspondence check (mandatory): verify computed tensors in
#    compiled unit match the .av manifest tensor block. Fails fast when either
#    side lacks a tensor block instead of silently skipping.
TENSOR_BLOCK=$(awk '/^tensors:/{flag=1;next} /^(meta|end):/{flag=0} flag' "$AV_MANIFEST")
if [ -z "$TENSOR_BLOCK" ]; then
    echo "T2 tensor-correspondence FAILED: .av manifest has no tensor block" >&2
    exit 6
fi
COMPILED_TENSOR_BLOCK=$(awk '/^tensors:/{flag=1;next} /^(meta|end):/{flag=0} flag' "$COMPILED_OUT" 2>/dev/null || echo "")
if [ -z "$COMPILED_TENSOR_BLOCK" ]; then
    echo "T2 tensor-correspondence FAILED: compiled unit has no tensor block" >&2
    exit 6
fi
if [ "$TENSOR_BLOCK" != "$COMPILED_TENSOR_BLOCK" ]; then
    echo "T2 tensor-correspondence FAILED: .av tensors differ from compiled unit" >&2
    echo "Expected (from .av):" >&2
    echo "$TENSOR_BLOCK" >&2
    echo "Got (from compiled):" >&2
    echo "$COMPILED_TENSOR_BLOCK" >&2
    exit 6
fi

# 3. Register polyglot descriptor alongside the .av manifest (provenance
#    linkage). polyglot_target names the intended compilation target;
#    the compiled unit is now written to COMPILED_OUT.
cat > "$POLY_OUT" <<POLYEOF
polyglot_target: rust-av
compiler: rustc_codegen_pirtm
descriptor: $DESCRIPTOR
av_manifest: $AV_MANIFEST
compiled_unit: $COMPILED_OUT
semantic_hash: $( "$CORE_VERIFY" "$DESCRIPTOR" | sed -n 's/.*hash=\([^ ]*\).*/\1/p' )
status: verified
POLYEOF

echo "polyglot descriptor emitted: $POLY_OUT"
echo "compiled unit emitted: $COMPILED_OUT"
echo "T2 tensor-correspondence: PASS"
