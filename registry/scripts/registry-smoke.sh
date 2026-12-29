#!/usr/bin/env bash
# Start the registry on a temp root and run the endpoint table from the review.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TMP="$(mktemp -d)"
PID=""
cleanup() { [ -n "$PID" ] && kill "$PID" 2>/dev/null || true; rm -rf "$TMP"; }
trap cleanup EXIT
mkdir -p "$TMP/objects"
PAYLOAD="registry-smoke-payload"
H=$(printf '%s' "$PAYLOAD" | sha256sum | cut -d' ' -f1)
mkdir -p "$TMP/objects/${H:0:2}"
printf '%s' "$PAYLOAD" > "$TMP/objects/${H:0:2}/$H"
printf '{"seed_manifest_sha256":"sha256:%s","objects":[{"uor_addr":"sha256:%s"}],"kappa":[]}' "$H" "$H" > "$TMP/objects/index.json"

PORT="${PORT:-3111}"
REGISTRY_ROOT="$TMP" PORT="$PORT" node "$ROOT/dist/main.js" >/tmp/regsmoke.log 2>&1 &
PID=$!
sleep 1

pass=0; fail=0
check() {
  if [ "$2" = "$3" ]; then echo "  ok  $1 ($3)"; pass=$((pass+1));
  else echo "  FAIL $1 (expected $2, got $3)"; fail=$((fail+1)); fi
}
B="http://127.0.0.1:$PORT"

check "health NOT_EVALUATED" "true" "$(curl -s $B/v1/health | grep -q 'chain_verdict.*NOT_EVALUATED' && echo true || echo false)"
check "uor ok" "200" "$(curl -s -o /dev/null -w '%{http_code}' $B/v1/uor/$H)"
check "uor absent" "404" "$(curl -s -o /dev/null -w '%{http_code}' $B/v1/uor/$(printf 'a%.0s' {1..64}))"
check "uor malformed" "400" "$(curl -s -o /dev/null -w '%{http_code}' $B/v1/uor/abc)"
check "uor traversal" "404" "$(curl -s -o /dev/null -w '%{http_code}' --path-as-is "$B/v1/uor/../../etc/passwd")"
check "verify ok" "200" "$(curl -s -o /dev/null -w '%{http_code}' -X POST -d "{\"uor_addr\":\"$H\"}" $B/v1/verify)"
check "verify malformed" "400" "$(curl -s -o /dev/null -w '%{http_code}' -X POST -d '{"uor_addr":"zz"}' $B/v1/verify)"
check "verify absent" "404" "$(curl -s -o /dev/null -w '%{http_code}' -X POST -d "{\"uor_addr\":\"$(printf 'b%.0s' {1..64})\"}" $B/v1/verify)"
check "POST uor 405" "405" "$(curl -s -o /dev/null -w '%{http_code}' -X POST $B/v1/uor/$H)"
check "HEAD uor" "200" "$(curl -s -o /dev/null -w '%{http_code}' -I $B/v1/uor/$H)"
check "oversize 400" "400" "$(curl -s -o /dev/null -w '%{http_code}' -X POST --data-binary @<(python3 -c "import json;print(json.dumps({'uor_addr':'a'*64,'pad':'x'*70000}))") $B/v1/verify)"

# signature: generate keypair, sign known blob, verify ok; flip byte, verify fail
if openssl list -signature-algorithms 2>/dev/null | grep -qi ml-dsa; then
  openssl genpkey -algorithm ML-DSA-87 -out "$TMP/key.pem" 2>/dev/null
  openssl pkey -in "$TMP/key.pem" -pubout -out "$TMP/pub.pem" 2>/dev/null
  printf 'smoke-payload' > "$TMP/msg.bin"
  openssl pkeyutl -sign -rawin -inkey "$TMP/key.pem" -in "$TMP/msg.bin" -out "$TMP/msg.sig" 2>/dev/null
  SMOKE_HASH=$(sha256sum "$TMP/msg.bin" | cut -d' ' -f1)
  mkdir -p "$TMP/objects/${SMOKE_HASH:0:2}"
  cp "$TMP/msg.bin" "$TMP/objects/${SMOKE_HASH:0:2}/$SMOKE_HASH"
  python3 - "$TMP/objects/index.json" "$SMOKE_HASH" <<'PYEOF'
import json, sys
idx = json.load(open(sys.argv[1]))
h = sys.argv[2]
if not any(o["uor_addr"] == "sha256:"+h for o in idx.get("objects", [])):
    idx.setdefault("objects", []).append({"uor_addr": "sha256:"+h})
json.dump(idx, open(sys.argv[1], "w"))
PYEOF
  SIG_B64=$(base64 -w0 "$TMP/msg.sig")
  PUB_JSON=$(python3 -c "import json; print(json.dumps(open('$TMP/pub.pem').read()))")
  # helper: build verify JSON and call the endpoint
  verify_sig() {
    python3 -c "
import json, os, subprocess
body = json.dumps({'uor_addr': os.environ['H'], 'signature': os.environ['SIG'], 'pubkey': json.loads(os.environ['PUB'])})
print(subprocess.run(['curl','-s','-X','POST','-H','content-type: application/json','-d',body, os.environ.get('B','http://127.0.0.1:3111')+'/v1/verify'], capture_output=True, text=True).stdout)
" <<< ""
  }
  # need env; use env prefix
  check "sig verify ok" "ok" "$(H="$SMOKE_HASH" SIG="$SIG_B64" PUB="$PUB_JSON" B="$B" verify_sig | grep -q '"signature_verdict":"ok"' && echo ok || echo fail)"
  TAMPERED=$(SIG_B64="$SIG_B64" python3 -c "
import base64, os
sig = bytearray(base64.b64decode(os.environ['SIG_B64']))
sig[0] ^= 0xff
print(base64.b64encode(bytes(sig)).decode())
")
  check "sig verify tampered" "fail" "$(H="$SMOKE_HASH" SIG="$TAMPERED" PUB="$PUB_JSON" B="$B" verify_sig | grep -q '"signature_verdict":"fail"' && echo fail || echo ok)"
else
  echo "  skip sig tests (no ML-DSA on host)"
fi
echo "---"
echo "passed: $pass, failed: $fail"
[ "$fail" -eq 0 ]
