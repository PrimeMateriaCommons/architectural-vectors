import test from "node:test";
import assert from "node:assert/strict";
import crypto from "node:crypto";
import {
  AvmailService,
  compactCanonical,
  computeMessageId,
  deriveAvmailAddress,
} from "../src/avmail/avmail_service.mjs";

const serverKeys = crypto.generateKeyPairSync("ed25519");
const clientKeys = crypto.generateKeyPairSync("ed25519");
const gwKeys = crypto.generateKeyPairSync("ed25519");

test("Phase 4: compactCanonical prohibits IEEE 754 floats", () => {
  assert.throws(() => compactCanonical({ amount: 1.5 }), /FLOAT_PROHIBITED/);
});

test("Phase 4: messageId strips sig to prevent malleability", () => {
  const env1 = { spec: "av/mail/v1", from: "a", to: "b", body: "hi", sig: "sig1" };
  const env2 = { spec: "av/mail/v1", from: "a", to: "b", body: "hi", sig: "sig2" };
  assert.equal(computeMessageId(env1), computeMessageId(env2));
});

test("Phase 4: idempotent relay + dual receipts + self-certifying address", () => {
  const addr = deriveAvmailAddress(clientKeys.publicKey.export({ type: "spki", format: "pem" }), 1);
  assert.ok(addr.startsWith("avmail:"));

  const svc = new AvmailService(serverKeys);
  const env = { spec: "av/mail/v1", from: addr, to: addr, body: "hello", sig: "s" };
  const r1 = svc.relay(env);
  const r2 = svc.relay(env);
  assert.equal(r1.idempotent, false);
  assert.equal(r2.idempotent, true);
  assert.equal(r1.messageId, r2.messageId);
  assert.equal(r1.receipt.spec, "av/mail-delivery-receipt/v1");

  const rec = svc.submitRecipientReceipt(r1.messageId, clientKeys.privateKey);
  assert.equal(rec.spec, "av/mail-receipt/v1");
});

test("Phase 4: untrusted SMTP gateway fails closed on key revocation", () => {
  const svc = new AvmailService(serverKeys);
  svc.registerGateway("smtp-gw-1", gwKeys.publicKey);
  const ok = svc.deliverFromSmtpGateway({
    gatewayId: "smtp-gw-1",
    envelope: { spec: "av/mail/v1", body: "from-smtp" },
    botBudget: 10,
  });
  assert.equal(ok.idempotent, false);

  svc.revokeGateway("smtp-gw-1");
  assert.throws(
    () => svc.deliverFromSmtpGateway({ gatewayId: "smtp-gw-1", envelope: { spec: "av/mail/v1", body: "x" } }),
    /GATEWAY_REVOKED_OR_UNKNOWN/
  );
});
