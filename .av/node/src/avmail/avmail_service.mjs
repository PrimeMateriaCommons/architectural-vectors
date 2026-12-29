import crypto from "node:crypto";

export function compactCanonical(value) {
  if (value === null) return "null";
  if (typeof value === "boolean") return value ? "true" : "false";
  if (typeof value === "number") {
    if (!Number.isInteger(value)) {
      throw new Error("FLOAT_PROHIBITED: IEEE 754 floats are prohibited in av/mail/v1");
    }
    return String(value);
  }
  if (typeof value === "string") return JSON.stringify(value);
  if (Array.isArray(value)) {
    return "[" + value.map(compactCanonical).join(",") + "]";
  }
  if (typeof value === "object") {
    const keys = Object.keys(value).sort();
    return (
      "{" +
      keys.map((k) => JSON.stringify(k) + ":" + compactCanonical(value[k])).join(",") +
      "}"
    );
  }
  throw new Error(`UNSUPPORTED_TYPE: ${typeof value}`);
}

export function computeMessageId(envelope) {
  const unsigned = { ...envelope };
  delete unsigned.sig;
  const bytes = Buffer.from(compactCanonical(unsigned), "utf8");
  return "sha256:" + crypto.createHash("sha256").update(bytes).digest("hex");
}

export function deriveAvmailAddress(publicKeyPem, generation = 1) {
  const h = crypto
    .createHash("sha256")
    .update(publicKeyPem)
    .update(String(generation))
    .digest("hex")
    .slice(0, 32);
  return `avmail:${h}`;
}

export class AvmailService {
  constructor(serverKeyPair) {
    this.serverKeyPair = serverKeyPair;
    this.messages = new Map();
    this.deliveryReceipts = new Map();
    this.recipientReceipts = new Map();
    this.gateways = new Map(); // gatewayId -> { publicKey, revoked }
  }

  registerGateway(gatewayId, publicKey) {
    this.gateways.set(gatewayId, { publicKey, revoked: false });
  }

  revokeGateway(gatewayId) {
    const gw = this.gateways.get(gatewayId);
    if (gw) gw.revoked = true;
  }

  relay(envelope) {
    const messageId = computeMessageId(envelope);
    if (this.messages.has(messageId)) {
      return { idempotent: true, messageId, receipt: this.deliveryReceipts.get(messageId) };
    }
    this.messages.set(messageId, envelope);
    const receiptCore = {
      spec: "av/mail-delivery-receipt/v1",
      messageId,
      status: "accepted",
    };
    const sig = crypto.sign(null, Buffer.from(compactCanonical(receiptCore), "utf8"), this.serverKeyPair.privateKey).toString("hex");
    const receipt = { ...receiptCore, sig };
    this.deliveryReceipts.set(messageId, receipt);
    return { idempotent: false, messageId, receipt };
  }

  submitRecipientReceipt(messageId, clientPrivateKey) {
    if (!this.messages.has(messageId)) {
      throw new Error("UNKNOWN_MESSAGE");
    }
    const core = { spec: "av/mail-receipt/v1", messageId, status: "decrypted" };
    const sig = crypto.sign(null, Buffer.from(compactCanonical(core), "utf8"), clientPrivateKey).toString("hex");
    const receipt = { ...core, sig };
    this.recipientReceipts.set(messageId, receipt);
    return receipt;
  }

  deliverFromSmtpGateway({ gatewayId, envelope, botBudget = 10 }) {
    const gw = this.gateways.get(gatewayId);
    if (!gw || gw.revoked) {
      throw new Error("GATEWAY_REVOKED_OR_UNKNOWN");
    }
    if (botBudget > 10) {
      throw new Error("BUDGET_EXCEEDED");
    }
    const tagged = { ...envelope, via: gatewayId, bot_budget: botBudget, origin_verified: false };
    return this.relay(tagged);
  }
}
