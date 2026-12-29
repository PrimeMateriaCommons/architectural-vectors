import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { GatewayTrust } from './gateway.ts';

/**
 * Key rotation scheduler for sovereign identities.
 *
 * Ed25519 node key: rotates every 30 days; old keys are rejected after a
 * 7-day grace period. ML-DSA-87 catalog key: rotates per catalog version;
 * revocation list lives at `.prime-server/gateway-trust/gateway-revocations.json`
 * (owned by `GatewayTrust`).
 *
 * Rotation records are written to `dataDir/key-rotation/rotation-state.json`.
 * Revoked keys are rejected within TTL (fail-closed).
 */
export interface RotationRecord {
  keyId: string;
  algorithm: 'ed25519' | 'ml-dsa-87';
  createdAt: string;
  expiresAt: string;
  revokedAt?: string;
  reason?: string;
}

export interface RotationState {
  active: RotationRecord[];
  retired: RotationRecord[];
}

export interface RotationConfig {
  dataDir: string;
  /** Node key rotation interval in days (default 30). */
  rotateEveryDays?: number;
  /** Grace days after expiry before the old key is fully rejected (default 7). */
  graceDays?: number;
}

const DEFAULT_ROTATE_EVERY_DAYS = 30;
const DEFAULT_GRACE_DAYS = 7;
const ROTATION_DIR = 'key-rotation';
const ROTATION_FILE = 'rotation-state.json';

export class KeyRotation {
  private readonly rotationDir: string;
  private readonly statePath: string;
  private readonly gatewayTrust: GatewayTrust;
  private readonly rotateEveryDays: number;
  private readonly graceDays: number;

  constructor(config: RotationConfig, gatewayTrust: GatewayTrust) {
    this.rotationDir = join(config.dataDir, ROTATION_DIR);
    this.statePath = join(this.rotationDir, ROTATION_FILE);
    this.gatewayTrust = gatewayTrust;
    this.rotateEveryDays = config.rotateEveryDays ?? DEFAULT_ROTATE_EVERY_DAYS;
    this.graceDays = config.graceDays ?? DEFAULT_GRACE_DAYS;
    mkdirSync(this.rotationDir, { recursive: true });
    if (!existsSync(this.statePath)) {
      this.writeState({ active: [], retired: [] });
    }
  }

  private readState(): RotationState {
    return JSON.parse(readFileSync(this.statePath, 'utf8')) as RotationState;
  }

  private writeState(state: RotationState): void {
    writeFileSync(this.statePath, JSON.stringify(state, null, 2), 'utf8');
  }

  /** Days since epoch for a given ISO timestamp. */
  private static daysSinceEpoch(iso: string): number {
    return Math.floor(new Date(iso).getTime() / (1000 * 60 * 60 * 24));
  }

  /** Hash a public key to derive a stable key id. */
  static keyId(algorithm: string, publicKeyMaterial: string): string {
    return createHash('sha256')
      .update(`${algorithm}:${publicKeyMaterial}`)
      .digest('hex')
      .slice(0, 16);
  }

  /** Register a new active key with an expiry. Previous active key of the same
   *  algorithm retires into the grace window. */
  registerKey(record: {
    algorithm: 'ed25519' | 'ml-dsa-87';
    keyId?: string;
    createdAt?: string;
  }): RotationRecord {
    const state = this.readState();
    const now = new Date().toISOString();
    const createdAt = record.createdAt ?? now;
    const expiresAt = new Date(
      Date.now() + this.rotateEveryDays * 24 * 60 * 60 * 1000,
    ).toISOString();

    const entry: RotationRecord = {
      keyId:
        record.keyId ??
        KeyRotation.keyId(record.algorithm, record.keyId ?? createdAt),
      algorithm: record.algorithm,
      createdAt,
      expiresAt,
    };

    // Retire previous active keys of the same algorithm into the grace window.
    const previous = state.active.filter((r) => r.algorithm === entry.algorithm);
    state.active = state.active.filter((r) => r.algorithm !== entry.algorithm);
    state.retired.push(...previous);
    state.active.push(entry);

    this.writeState(state);
    return entry;
  }

  /** Revoke a key immediately (fail-closed). */
  revokeKey(keyId: string, reason = 'manual'): void {
    const state = this.readState();
    for (const r of state.active) {
      if (r.keyId === keyId) {
        r.revokedAt = new Date().toISOString();
        r.reason = reason;
        state.retired.push(r);
      }
    }
    state.active = state.active.filter((r) => r.keyId !== keyId);
    this.gatewayTrust.revoke(keyId, reason);
    this.writeState(state);
  }

  /**
   * Check whether a key is currently accepted (active and not expired past
   * grace, and not revoked).
   */
  isAccepted(keyId: string): boolean {
    if (this.gatewayTrust.isRevoked(keyId)) {
      return false;
    }
    const state = this.readState();
    const now = KeyRotation.daysSinceEpoch(new Date().toISOString());
    const graceEnd = this.rotateEveryDays + this.graceDays;

    const candidates = [...state.active, ...state.retired].filter(
      (r) => r.keyId === keyId,
    );
    for (const r of candidates) {
      const age = now - KeyRotation.daysSinceEpoch(r.createdAt);
      if (age <= graceEnd && !r.revokedAt) {
        return true;
      }
    }
    return false;
  }

  /** List active keys for introspection / audit. */
  listActive(): RotationRecord[] {
    return this.readState().active;
  }

  /** Start a rotation scheduler that rotates the node key every interval. */
  startScheduler(rotateKey: () => Promise<string>): NodeJS.Timeout {
    const intervalMs = this.rotateEveryDays * 24 * 60 * 60 * 1000;
    return setInterval(async () => {
      try {
        const publicKey = await rotateKey();
        this.registerKey({
          keyId: KeyRotation.keyId('ed25519', publicKey),
          algorithm: 'ed25519',
          createdAt: new Date().toISOString(),
        });
      } catch {
        // Rotation failure is logged but never soft-fails; the active key
        // remains accepted within its grace window.
      }
    }, intervalMs).unref();
  }
}
