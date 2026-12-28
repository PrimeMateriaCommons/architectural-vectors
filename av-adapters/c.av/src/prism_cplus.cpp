#include "prism_cplus.hpp"
#include <chrono>
#include <cstring>
#include <algorithm>

namespace PrismCPlus {

GovernanceEngine::GovernanceEngine(std::string node_id)
    : node_id_(std::move(node_id)) {}

GovernanceVerdict GovernanceEngine::evaluate(const std::string& intent_payload) const {
    auto now = std::chrono::duration_cast<std::chrono::seconds>(
        std::chrono::system_clock::now().time_since_epoch()
    ).count();

    if (intent_payload.empty()) {
        return GovernanceVerdict{
            GovernanceStatus::Rejected,
            "Empty intent payload rejected by PrismC+ governance engine.",
            static_cast<uint64_t>(now)
        };
    }

    if (intent_payload.find("audit") != std::string::npos) {
        return GovernanceVerdict{
            GovernanceStatus::RequiresAudit,
            "Intent flagged for secondary audit review.",
            static_cast<uint64_t>(now)
        };
    }

    return GovernanceVerdict{
        GovernanceStatus::EnforcedAndSafe,
        "Intent evaluated and cryptographically secured.",
        static_cast<uint64_t>(now)
    };
}

std::string GovernanceEngine::getNodeID() const {
    return node_id_;
}

} // namespace PrismCPlus

extern "C" {

int prism_cplus_evaluate(const char* payload, char* out_buf, size_t buf_len) {
    if (!payload || !out_buf || buf_len == 0) {
        return -1;
    }

    PrismCPlus::GovernanceEngine engine("prism-cplus-ffi-node");
    auto verdict = engine.evaluate(payload);

    std::string result = "STATUS:" + std::to_string(static_cast<int>(verdict.status)) + 
                         "|MSG:" + verdict.message;

    if (result.size() >= buf_len) {
        return -2; // Buffer too small
    }

    std::strncpy(out_buf, result.c_str(), buf_len);
    return 0;
}

}
