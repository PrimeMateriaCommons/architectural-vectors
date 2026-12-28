export interface GovernanceIntent {
  action: string;
  payload: Record<string, unknown>;
  timestamp: number;
}

export function validateGovernanceIntent(input: string): GovernanceIntent {
  try {
    const data = JSON.parse(input) as GovernanceIntent;
    if (!data.action || typeof data.timestamp !== 'number') {
      throw new Error('Malformed governance intent structure');
    }
    return data;
  } catch (err) {
    throw new Error(`PrismTS Validation Error: ${(err as Error).message}`);
  }
}
