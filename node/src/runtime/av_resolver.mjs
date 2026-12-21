import fs from "node:fs";
import path from "node:path";

const ALLOWED_SUBDIRS = new Set(["mailboxes", "messages", "blobs", "receipts"]);

export class SandboxError extends Error {
  constructor(code, message) {
    super(message);
    this.code = code;
  }
}

export function resolveConfinedPath(dataDir, relPath) {
  if (typeof relPath !== "string" || relPath.length === 0) {
    throw new SandboxError("INVALID_PATH", "Path must be a non-empty string");
  }
  const root = fs.realpathSync(dataDir);
  const firstSegment = relPath.split(/[\\/]/)[0];
  if (!ALLOWED_SUBDIRS.has(firstSegment)) {
    throw new SandboxError("EGRESS_PATH_DENIED", `Subdir not allowed: ${firstSegment}`);
  }
  const candidate = path.resolve(root, relPath);
  if (!candidate.startsWith(root + path.sep)) {
    throw new SandboxError("PATH_TRAVERSAL", "Path escapes dataDir");
  }
  return candidate;
}

export function runWasmBounded({
  dataDir,
  targetPath,
  botBudget = 10,
  networkRequested = false,
  allowedPeers = [],
  peer = null,
  cpuMs = 50,
  maxCpuMs = 500,
  handler = () => ({ ok: true }),
}) {
  if (typeof botBudget !== "number" || botBudget < 0 || botBudget > 10) {
    throw new SandboxError("BUDGET_EXCEEDED", `bot_budget must be 0..10, got ${botBudget}`);
  }
  if (cpuMs > maxCpuMs) {
    throw new SandboxError("CPU_LIMIT_EXCEEDED", `cpuMs ${cpuMs} > maxCpuMs ${maxCpuMs}`);
  }
  if (networkRequested) {
    if (!peer || !allowedPeers.includes(peer)) {
      throw new SandboxError("NETWORK_EGRESS_DENIED", "Outbound network disabled by default");
    }
  }
  const confined = resolveConfinedPath(dataDir, targetPath);
  return handler({ confinedPath: confined, botBudget });
}
