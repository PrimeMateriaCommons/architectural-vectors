// src/index.ts
function validateGovernanceIntent(input) {
  try {
    const data = JSON.parse(input);
    if (!data.action || typeof data.timestamp !== "number") {
      throw new Error("Malformed governance intent structure");
    }
    return data;
  } catch (err) {
    throw new Error(`PrismTS Validation Error: ${err.message}`);
  }
}
export {
  validateGovernanceIntent
};
