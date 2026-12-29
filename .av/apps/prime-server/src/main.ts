import { join } from 'node:path';
import { readFileSync } from 'node:fs';
import { startAvDnsServer } from './dns/av_dns.ts';
import { createPrimeServer } from './server.ts';

const host = process.env.PRIME_HOST ?? '127.0.0.1';
const port = Number(process.env.PRIME_PORT ?? 8443);
const dnsPort = Number(process.env.PRIME_DNS_PORT ?? 5354);
const tls = process.env.PRIME_TLS !== 'false';
if (!tls) {
  console.warn('[pirtmd] SECURITY WARNING: TLS disabled via PRIME_TLS=false; serving plaintext HTTP. Not for production use.');
}
const proto = tls ? 'https' : 'http';
const defaultDomain = process.env.PRIME_DOMAIN ?? 'prime-materia.av';
const upstreamUrl = process.env.PRIME_UPSTREAM_URL;
const dataDir = process.env.PRIME_DATA_DIR ?? join(process.cwd(), '.prime-server');

const instance = await createPrimeServer({ host, port, tls, dataDir, defaultDomain, upstreamUrl });

// Register the prime-server UI as a sovereign .av webpage (public, no mTLS on /).
const htmlPath = join(process.cwd(), 'dist', 'ui', 'index.html');
const htmlContent = readFileSync(htmlPath, 'utf8');
const regDecision = await instance.resolver.register({
  id: 'prime-server-ui',
  domain: defaultDomain,
  lipschitzBound: 0,
  coneVerified: true,
  entrypoint: 'index.html',
  payload: { html: htmlContent },
});
if (!regDecision.allowed) {
  console.warn(`[pirtmd] Failed to register .av domain ${defaultDomain}: ${regDecision.reason}`);
} else {
  console.log(`[pirtmd] Registered .av webpage at ${proto}://${defaultDomain}:${port}/`);
}

instance.server.listen(port, host, () => {
  console.log(`[pirtmd] Sovereign .av node listening at ${proto}://${host}:${port}`);
  console.log(`[pirtmd] Merkle root: ${instance.dag.root}`);
  console.log(`[pirtmd] Registered .av domains: ${instance.resolver.listDomains().join(', ')}`);
});

startAvDnsServer({ host, port: dnsPort })
  .then((dns) => {
    console.log(`[pirtmd] .av DNS resolver listening on ${host}:${dns.port}`);
  })
  .catch((err) => {
    console.warn(`[pirtmd] DNS server not started: ${err instanceof Error ? err.message : String(err)}`);
  });
