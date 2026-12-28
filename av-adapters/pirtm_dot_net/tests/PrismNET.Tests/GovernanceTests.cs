using Xunit;
using PrismNET.Core;

namespace PrismNET.Tests
{
    public class GovernanceTests
    {
        [Fact]
        public void Engine_Initializes_With_NodeId()
        {
            var engine = new GovernanceEngine("test-node-net");
            Assert.Equal("test-node-net", engine.NodeId);
        }

        [Fact]
        public void Evaluate_Returns_Safe_For_Valid_Payload()
        {
            var engine = new GovernanceEngine("test-node-net");
            var verdict = engine.Evaluate("deploy-microservice");
            Assert.Equal(GovernanceStatus.EnforcedAndSafe, verdict.Status);
        }

        [Fact]
        public void Evaluate_Returns_RequiresAudit_When_Audit_Keyword_Present()
        {
            var engine = new GovernanceEngine("test-node-net");
            var verdict = engine.Evaluate("audit-compliance-rules");
            Assert.Equal(GovernanceStatus.RequiresAudit, verdict.Status);
        }

        [Fact]
        public void Evaluate_Returns_Rejected_For_Empty_Payload()
        {
            var engine = new GovernanceEngine("test-node-net");
            var verdict = engine.Evaluate("");
            Assert.Equal(GovernanceStatus.Rejected, verdict.Status);
        }
    }
}
