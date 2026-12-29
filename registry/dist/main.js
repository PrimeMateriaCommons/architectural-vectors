import { createServer } from "node:http";
import { readFileSync, writeFileSync, existsSync, statSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { execFile } from "node:child_process";
import { join, resolve, sep } from "node:path";
import { createHash } from "node:crypto";
const ROOT = resolve(process.env.REGISTRY_ROOT ?? ".");
const PORT = Number(process.env.PORT ?? 3000);
const MAX_BODY = 64 * 1024;
const SHA_RE = /^[0-9a-f]{64}$/;
const HUB_TIMEOUT_MS = 2000;
// object store lives under ROOT/objects (curated small dir), never repo root
const OBJ_ROOT = resolve(ROOT, "objects");
function objectPath(hash) {
    const p = join(OBJ_ROOT, hash.slice(0, 2), hash);
    // defense in depth: resolve and confirm containment
    const rp = resolve(p);
    if (!rp.startsWith(resolve(OBJ_ROOT) + sep))
        throw new Error("path escape");
    return rp;
}
function send(res, status, body, headers = {}) {
    const json = typeof body === "string" ? body : JSON.stringify(body);
    res.writeHead(status, { "content-type": "application/json", ...headers });
    res.end(json);
}
function readJsonBody(req, limit) {
    return new Promise((resolve, reject) => {
        let size = 0;
        const chunks = [];
        let tooLarge = false;
        req.on("data", (c) => {
            size += c.length;
            if (size > limit) {
                tooLarge = true;
                return;
            } // keep draining so the response can be sent
            chunks.push(c);
        });
        req.on("end", () => {
            if (tooLarge) {
                reject(new Error("body too large"));
                return;
            }
            resolve(Buffer.concat(chunks).toString("utf8"));
        });
        req.on("error", reject);
    });
}
function countObjects() {
    try {
        const idx = JSON.parse(readFileSync(join(OBJ_ROOT, "index.json"), "utf8"));
        return idx.objects?.length ?? 0;
    }
    catch {
        return 0;
    }
}
function getHealth() {
    return { status: "ok", version: "0.1.0", chain_verdict: "NOT_EVALUATED", objects_indexed: countObjects() };
}
async function handle(req, res) {
    const url = new URL(req.url ?? "/", `http://${req.headers.host}`);
    const p = url.pathname;
    if (p === "/v1/health" && req.method === "GET") {
        return send(res, 200, getHealth(), { "cache-control": "no-store" });
    }
    // content-addressed object store: GET/HEAD only
    // malformed hash (well-formed /v1/uor/<something> but not 64 hex) -> 400
    const malformed = /^\/v1\/uor\/(?!([0-9a-f]{64})$)\S+$/.test(p);
    if (malformed)
        return send(res, 400, { error: "malformed hash" });
    const m = p.match(/^\/v1\/uor\/([0-9a-f]{64})$/);
    if (m) {
        if (req.method !== "GET" && req.method !== "HEAD")
            return send(res, 405, { error: "method not allowed" });
        const hash = m[1];
        let file;
        try {
            file = objectPath(hash);
        }
        catch {
            return send(res, 400, { error: "invalid hash" });
        }
        if (!existsSync(file) || !statSync(file).isFile())
            return send(res, 404, { error: "unknown hash" });
        const bytes = readFileSync(file);
        if (createHash("sha256").update(bytes).digest("hex") !== hash)
            return send(res, 500, { error: "integrity mismatch" });
        const etag = `"sha256-${hash.slice(0, 32)}"`;
        if (req.headers["if-none-match"] === etag)
            return res.writeHead(304, { etag, "cache-control": "public, max-age=31536000, immutable" }).end();
        res.writeHead(200, {
            "content-type": "application/octet-stream",
            "content-length": String(bytes.length),
            "cache-control": "public, max-age=31536000, immutable",
            "digest": `sha-256=${hash}`,
            etag,
        });
        if (req.method === "HEAD")
            return res.end();
        return res.end(bytes);
    }
    if (p === "/v1/verify" && req.method === "POST") {
        let body;
        try {
            body = await readJsonBody(req, MAX_BODY);
        }
        catch {
            return send(res, 400, { error: "bad json or body too large" });
        }
        let uorAddr;
        try {
            ({ uor_addr: uorAddr } = JSON.parse(body));
        }
        catch {
            return send(res, 400, { error: "bad json" });
        }
        if (!SHA_RE.test(uorAddr))
            return send(res, 400, { error: "malformed uor_addr" });
        let file;
        try {
            file = objectPath(uorAddr);
        }
        catch {
            return send(res, 400, { error: "invalid uor_addr" });
        }
        if (!existsSync(file))
            return send(res, 404, { hash_ok: false, signature_verdict: "not_evaluated", reason: "unknown hash" });
        const actual = createHash("sha256").update(readFileSync(file)).digest("hex");
        // signature verify optional: shell out to openssl only if ML-DSA present (checked at startup)
        let signatureVerdict = "not_evaluated";
        const reqBody = JSON.parse(body);
        if (reqBody.signature && MLDSA_SUPPORTED) {
            const sig = Buffer.from(reqBody.signature, "base64");
            const pubPem = reqBody.pubkey ?? (existsSync(join(ROOT, "keys", `${reqBody.key_id ?? ""}.pem`))
                ? readFileSync(join(ROOT, "keys", `${reqBody.key_id}.pem`), "utf8")
                : "");
            signatureVerdict = pubPem ? await verifySignature(file, sig, pubPem) : "unavailable";
        }
        return send(res, 200, { hash_ok: actual === uorAddr, signature_verdict: signatureVerdict, uor_addr: uorAddr, recomputed: actual });
    }
    if (p === "/v1/index" && req.method === "GET") {
        // discovery: current seed manifest hash, derived from same REGISTRY_ROOT, no new trust
        let manifest = { seed_manifest_sha256: null, kappa_index: [] };
        try {
            const idx = JSON.parse(readFileSync(join(OBJ_ROOT, "index.json"), "utf8"));
            manifest = { seed_manifest_sha256: idx.seed_manifest_sha256 ?? null, kappa_index: idx.kappa ?? [] };
        }
        catch {
            manifest = { seed_manifest_sha256: null, kappa_index: [] };
        }
        return send(res, 200, { manifests: manifest });
    }
    send(res, 404, { error: "not found" });
}
let MLDSA_SUPPORTED = false;
try {
    const { execFileSync } = await import("node:child_process");
    const out = execFileSync("openssl", ["list", "-signature-algorithms"], { encoding: "utf8" });
    MLDSA_SUPPORTED = /ml-dsa/i.test(out);
}
catch {
    MLDSA_SUPPORTED = false;
}
const OPENSSL = process.env.OPENSSL_PATH ?? "openssl";
function runOsslVerify(pubPem, data, sig) {
    const tmp = mkdtempSync(join(tmpdir(), "avreg-"));
    const dataFile = join(tmp, "data.bin");
    const sigFile = join(tmp, "sig.bin");
    const pubFile = join(tmp, "pub.pem");
    try {
        writeFileSync(dataFile, data);
        writeFileSync(sigFile, sig);
        writeFileSync(pubFile, pubPem);
    }
    catch {
        try {
            rmSync(tmp, { recursive: true, force: true });
        }
        catch { }
        return Promise.resolve("unavailable");
    }
    return new Promise((resolve) => {
        execFile(OPENSSL, [
            "pkeyutl", "-verify", "-pubin", "-inkey", pubFile, "-rawin",
            "-in", dataFile, "-sigfile", sigFile,
        ], { timeout: HUB_TIMEOUT_MS, encoding: "utf8" }, (err, stdout, stderr) => {
            // cleanup only after the callback: the temp dir must outlive the process invocation
            try {
                rmSync(tmp, { recursive: true, force: true });
            }
            catch { }
            resolve(err ? "fail" : "ok");
        });
    });
}
async function verifySignature(file, sig, pubPem) {
    if (!MLDSA_SUPPORTED || !pubPem)
        return "unavailable";
    return runOsslVerify(pubPem, readFileSync(file), sig);
}
const server = createServer((req, res) => {
    Promise.resolve(handle(req, res)).catch((e) => {
        if (!res.headersSent)
            send(res, 500, { error: "internal" });
        else
            res.end();
    });
});
server.listen(PORT, () => console.log(`av-registry listening on ${PORT}`));
