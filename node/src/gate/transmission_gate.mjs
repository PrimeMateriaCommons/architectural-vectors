import crypto from "node:crypto";

export function transmissionAuthorized(label) {
  return label === "transmission";
}

export function assertTransmissionAuthorized(label) {
  if (!transmissionAuthorized(label)) {
    throw new Error(`TRANSMISSION_NOT_AUTHORIZED: label=${label}`);
  }
}

export function mdCanon(rawText) {
  let text = rawText.replace(/^\uFEFF/, "");
  text = text.replace(/\r\n/g, "\n").replace(/\r/g, "\n");
  const lines = text.split("\n").map((l) => l.replace(/[ \t]+$/g, ""));
  let joined = lines.join("\n").replace(/\n+$/g, "");
  return joined + "\n";
}

export function sha256Prefixed(bytesOrString) {
  return "sha256:" + crypto.createHash("sha256").update(bytesOrString).digest("hex");
}
