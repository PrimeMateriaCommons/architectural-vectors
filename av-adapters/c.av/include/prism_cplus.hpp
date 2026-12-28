#ifndef PRISM_CPLUS_HPP
#define PRISM_CPLUS_HPP

#include <string>
#include <cstdint>
#include <memory>
#include <optional>

namespace PrismCPlus {

enum class GovernanceStatus : uint8_t {
    EnforcedAndSafe = 1,
    RequiresAudit = 2,
    Rejected = 3
};

struct GovernanceVerdict {
    GovernanceStatus status;
    std::string message;
    uint64_t timestamp;
};

class GovernanceEngine {
public:
    explicit GovernanceEngine(std::string node_id);
    ~GovernanceEngine() = default;

    GovernanceVerdict evaluate(const std::string& intent_payload) const;
    std::string getNodeID() const;

private:
    std::string node_id_;
};

} // namespace PrismCPlus

extern "C" {
    // C-ABI FFI exports for PrismΞX core integration
    int prism_cplus_evaluate(const char* payload, char* out_buf, size_t buf_len);
}

#endif // PRISM_CPLUS_HPP
