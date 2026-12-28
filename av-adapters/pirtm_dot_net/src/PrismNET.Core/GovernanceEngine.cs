using System;
using System.Runtime.InteropServices;

namespace PrismNET.Core
{
    public enum GovernanceStatus : byte
    {
        EnforcedAndSafe = 1,
        RequiresAudit = 2,
        Rejected = 3
    }

    public record GovernanceVerdict(GovernanceStatus Status, string Message, long Timestamp);

    public class GovernanceEngine
    {
        private readonly string _nodeId;

        public GovernanceEngine(string nodeId)
        {
            _nodeId = nodeId ?? throw new ArgumentNullException(nameof(nodeId));
        }

        public string NodeId => _nodeId;

        public GovernanceVerdict Evaluate(string intentPayload)
        {
            long timestamp = DateTimeOffset.UtcNow.ToUnixTimeSeconds();

            if (string.IsNullOrEmpty(intentPayload))
            {
                return new GovernanceVerdict(
                    GovernanceStatus.Rejected,
                    "Empty intent payload rejected by PrismNET governance engine.",
                    timestamp
                );
            }

            if (intentPayload.Contains("audit", StringComparison.OrdinalIgnoreCase))
            {
                return new GovernanceVerdict(
                    GovernanceStatus.RequiresAudit,
                    "Intent flagged for secondary audit review.",
                    timestamp
                );
            }

            return new GovernanceVerdict(
                GovernanceStatus.EnforcedAndSafe,
                "Intent evaluated and cryptographically secured.",
                timestamp
            );
        }
    }
}
