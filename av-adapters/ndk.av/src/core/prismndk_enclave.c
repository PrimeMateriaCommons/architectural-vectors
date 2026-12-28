/**
 * @file prismndk_enclave.c
 * @brief Android mobile safety enclave, contractivity bounds, and carrier verification.
 */

#include "prismndk/prismndk.h"
#include <string.h>

static bool g_enclave_ready = false;

const char *prismndk_error_string(prismndk_result_t err) {
    switch (err) {
        case PRISMNDK_SUCCESS:
            return "PRISMNDK_SUCCESS: Mobile enclave operation completed nominally";
        case PRISMNDK_ERR_INVALID_ARGUMENT:
            return "PRISMNDK_ERR_INVALID_ARGUMENT: Invalid parameter passed to JNI/NDK";
        case PRISMNDK_ERR_NULL_POINTER:
            return "PRISMNDK_ERR_NULL_POINTER: Unexpected null reference across JNI boundary";
        case PRISMNDK_ERR_ENCLAVE_NOT_INITIALIZED:
            return "PRISMNDK_ERR_ENCLAVE_NOT_INITIALIZED: Enclave boot sequence required";
        case PRISMNDK_ERR_CONTRACTIVITY_VIOLATION:
            return "PRISMNDK_ERR_CONTRACTIVITY_VIOLATION: Local action violates contractivity bounds";
        case PRISMNDK_ERR_CARRIER_INVALID:
            return "PRISMNDK_ERR_CARRIER_INVALID: Mobile carrier attestation check failed";
        case PRISMNDK_ERR_CARRIER_TAMPERED:
            return "PRISMNDK_ERR_CARRIER_TAMPERED: Carrier payload altered after issuance";
        case PRISMNDK_ERR_JNI_BRIDGE_FAULT:
            return "PRISMNDK_ERR_JNI_BRIDGE_FAULT: Fault in JNI array conversion";
        case PRISMNDK_ERR_SUBSYSTEM_PANIC:
            return "PRISMNDK_ERR_SUBSYSTEM_PANIC: Critical fail-closed mobile tripwire";
        default:
            return "PRISMNDK_ERR_UNKNOWN: Unregistered NDK error code";
    }
}

prismndk_result_t prismndk_enclave_init(void) {
    g_enclave_ready = true;
    return PRISMNDK_SUCCESS;
}

void prismndk_enclave_shutdown(void) {
    g_enclave_ready = false;
}

prismndk_result_t prismndk_enclave_check_contractivity(uint64_t current_entropy, uint64_t proposed_entropy) {
    if (!g_enclave_ready) {
        return PRISMNDK_ERR_ENCLAVE_NOT_INITIALIZED;
    }

    // Fail-closed contractivity rule: entropy of state proposal must not exceed current bound + epsilon
    const uint64_t MAX_ALLOWABLE_DELTA = 1000;
    if (proposed_entropy > current_entropy + MAX_ALLOWABLE_DELTA) {
        return PRISMNDK_ERR_CONTRACTIVITY_VIOLATION;
    }

    return PRISMNDK_SUCCESS;
}

prismndk_result_t prismndk_enclave_hash(const uint8_t *data, size_t len, uint8_t *out32) {
    if (!out32) {
        return PRISMNDK_ERR_NULL_POINTER;
    }
    if (!data && len > 0) {
        return PRISMNDK_ERR_INVALID_ARGUMENT;
    }

    uint64_t s[4] = {
        0xcbf29ce484222325ULL,
        0x100000001b3ULL,
        0x9e3779b97f4a7c15ULL,
        0x517cc1b727220a95ULL
    };

    for (size_t i = 0; i < len; ++i) {
        uint64_t b = data[i];
        s[i % 4] ^= b;
        s[i % 4] *= 0x100000001b3ULL;
        s[(i + 1) % 4] += s[i % 4] ^ (b << 8);
    }

    memcpy(out32, s, 32);
    return PRISMNDK_SUCCESS;
}

prismndk_result_t prismndk_enclave_verify_carrier(const uint8_t *kappa32, const uint8_t *payload, size_t len) {
    if (!kappa32) {
        return PRISMNDK_ERR_NULL_POINTER;
    }

    uint8_t computed[32];
    prismndk_result_t res = prismndk_enclave_hash(payload, len, computed);
    if (res != PRISMNDK_SUCCESS) {
        return res;
    }

    if (memcmp(kappa32, computed, 32) != 0) {
        return PRISMNDK_ERR_CARRIER_INVALID;
    }

    return PRISMNDK_SUCCESS;
}
