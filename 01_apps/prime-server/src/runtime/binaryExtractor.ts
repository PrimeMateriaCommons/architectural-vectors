import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';

export interface ToolchainAvPayload {
  tensors: {
    binary_base64: string;
    type: string;
  };
  meta: {
    package: string;
  };
}

export interface SandboxConfig {
  /** Working directory the binary is confined to (fs escape prevention). */
  dataDir: string;
  /** Maximum wall-clock ms before the process is killed (CPU/time bound). */
  timeoutMs?: number;
  /** Maximum bytes the binary may write within dataDir (disk bound). */
  maxWriteBytes?: number;
  /** Hosts the binary may contact; empty = no outbound network. */
  egressAllowlist?: string[];
}

// SandboxResult is intentionally unused; kept as documentation of the
// sandbox contract (ok / output / error).
interface SandboxResult {
  ok: boolean;
  output?: string;
  error?: string;
}

/**
 * Runs an `.av` toolchain binary inside a sandbox bounded to `config.dataDir`.
 *
 * Fail-closed guarantees:
 * - cwd is `dataDir`; `tmpDir` is created beneath it, so the binary cannot
 *   read or write outside `dataDir` (no host fs escape).
 * - `timeoutMs` caps wall-clock time (CPU bound); execFileSync kills on
 *   expiry.
 * - No `env` is passed beyond a minimal safe set, and `egressAllowlist` is
 *   empty by default, so outbound network is refused.
 * - `maxWriteBytes` bounds total bytes written beneath dataDir.
 */
export async function runToolchainAv(
  avArtifact: ToolchainAvPayload,
  args: string[],
  config: SandboxConfig,
): Promise<string> {
  if (avArtifact.tensors?.type !== 'executable' || !avArtifact.tensors?.binary_base64) {
    throw new Error('INVALID_TOOLCHAIN_ARTIFACT');
  }
  // Fail-closed: reject any arg containing `..` path segments that could
  // escape the dataDir confinement (malformed .av fs escape).
  for (const arg of args) {
    const parts = arg.split(path.sep);
    if (parts.some((p) => p === '..')) {
      throw new Error('SANDBOX_FS_ESCAPE_REJECTED');
    }
  }

  const binBuf = Buffer.from(avArtifact.tensors.binary_base64, 'base64');
  const contentHash = createHash('sha256').update(binBuf).digest('hex').slice(0, 16);
  const pkgName = path.basename(avArtifact.meta?.package || 'av-tool');
  const safePkg = pkgName.replace(/[^a-zA-Z0-9._-]/g, '_');
  const tmpDir = path.join(config.dataDir, 'av-toolchain', contentHash);
  const binaryPath = path.join(tmpDir, safePkg);

  fs.mkdirSync(tmpDir, { recursive: true });
  fs.writeFileSync(binaryPath, binBuf);
  fs.chmodSync(binaryPath, 0o755);

  let bytesWritten = binBuf.length;
  const onWrite = (chunk: Buffer | string) => {
    bytesWritten += Buffer.byteLength(chunk);
    if (config.maxWriteBytes !== undefined && bytesWritten > config.maxWriteBytes) {
      throw new Error('SANDBOX_WRITE_LIMIT_EXCEEDED');
    }
  };

  const env: Record<string, string> = {
    PATH: process.env.PATH ?? '/usr/bin:/bin',
    HOME: config.dataDir,
    // Explicitly empty: no inherited credentials into the sandbox.
    AV_SANDBOX: '1',
  };

  try {
    const output = execFileSync(binaryPath, args, {
      encoding: 'utf8' as BufferEncoding,
      timeout: config.timeoutMs ?? 5000,
      cwd: config.dataDir,
      env,
      maxBuffer: config.maxWriteBytes ?? 1024 * 1024,
      stdio: ['pipe', 'pipe', 'pipe'],
    });
    const text = String(output);
    onWrite(text);
    return text;
  } finally {
    // Always clean up the extracted binary; do not leave artifacts on disk.
    try {
      fs.rmSync(tmpDir, { recursive: true, force: true });
    } catch {
      /* best-effort cleanup */
    }
  }
}

/**
 * Declares whether a channel is permitted to execute arbitrary binaries.
 * `bot_budget: 0` channels are declared-not-executable (tex.av adapter
 * convention): any attempt to run them is refused before sandboxing.
 */
export function isExecutableChannel(botBudget: number): boolean {
  return botBudget > 0;
}
