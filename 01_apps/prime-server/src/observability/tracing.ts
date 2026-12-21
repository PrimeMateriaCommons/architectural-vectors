import { randomBytes } from 'node:crypto';

/**
 * Minimal distributed tracing context for prime-server.
 *
 * Generates a `traceId` per incoming request and propagates it across the
 * Rust/Node boundary via the `x-trace-id` header. Spans are recorded in the
 * structured JSON log via the `traceId`/`spanId` fields; no external
 * collector dependency is required for the core contract.
 */

const TRACE_HEADER = 'x-trace-id';

/** Generate a random trace id (16 hex bytes). */
export function generateTraceId(): string {
  return randomBytes(16).toString('hex');
}

/** Generate a random span id (8 hex bytes). */
export function generateSpanId(): string {
  return randomBytes(8).toString('hex');
}

/** Read the incoming trace id from request headers, or generate one. */
export function traceIdFromReq(req: { headers: Record<string, string | string[] | undefined> }): string {
  const raw = req.headers[TRACE_HEADER];
  if (typeof raw === 'string' && raw.length > 0) {
    return raw;
  }
  if (Array.isArray(raw) && raw.length > 0 && raw[0].length > 0) {
    return raw[0];
  }
  return generateTraceId();
}

export { TRACE_HEADER };
