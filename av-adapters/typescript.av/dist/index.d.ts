export interface GovernanceIntent {
    action: string;
    payload: Record<string, unknown>;
    timestamp: number;
}
export declare function validateGovernanceIntent(input: string): GovernanceIntent;
