#include "prism_cplus.hpp"
#include <iostream>
#include <cassert>

void test_engine_initialization() {
    PrismCPlus::GovernanceEngine engine("test-node-01");
    assert(engine.getNodeID() == "test-node-01");
    std::cout << "[PASS] test_engine_initialization\n";
}

void test_governance_evaluation() {
    PrismCPlus::GovernanceEngine engine("test-node-01");
    
    auto v1 = engine.evaluate("deploy-contract-v1");
    assert(v1.status == PrismCPlus::GovernanceStatus::EnforcedAndSafe);

    auto v2 = engine.evaluate("audit-security-policy");
    assert(v2.status == PrismCPlus::GovernanceStatus::RequiresAudit);

    auto v3 = engine.evaluate("");
    assert(v3.status == PrismCPlus::GovernanceStatus::Rejected);

    std::cout << "[PASS] test_governance_evaluation\n";
}

void test_ffi_boundary() {
    char buf[256];
    int res = prism_cplus_evaluate("safe-payload", buf, sizeof(buf));
    assert(res == 0);
    assert(std::string(buf).find("STATUS:1") != std::string::npos);
    std::cout << "[PASS] test_ffi_boundary\n";
}

int main() {
    std::cout << "=== Running PrismC+ Unit Tests ===\n";
    test_engine_initialization();
    test_governance_evaluation();
    test_ffi_boundary();
    std::cout << "=== All PrismC+ Tests Passed Successfully ===\n";
    return 0;
}
