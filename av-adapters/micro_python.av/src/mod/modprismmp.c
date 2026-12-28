/**
 * @file modprismmp.c
 * @brief Native C module implementing the 'prismmp' MicroPython module.
 */

#include "prismmp/modprismmp.h"
#include <string.h>

static bool g_module_registered = false;

prismmp_result_t prismmp_register_native_module(void) {
    g_module_registered = true;
    return PRISMMP_SUCCESS;
}

prismmp_result_t prismmp_mod_hash(const uint8_t *data, size_t len, uint8_t *out32) {
    if (!out32) {
        return PRISMMP_ERR_NULL_POINTER;
    }
    if (!data && len > 0) {
        return PRISMMP_ERR_INVALID_ARGUMENT;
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
    return PRISMMP_SUCCESS;
}

prismmp_result_t prismmp_mod_verify_carrier(const uint8_t *kappa32, const uint8_t *payload, size_t len) {
    if (!kappa32) {
        return PRISMMP_ERR_NULL_POINTER;
    }

    uint8_t computed[32];
    prismmp_result_t res = prismmp_mod_hash(payload, len, computed);
    if (res != PRISMMP_SUCCESS) {
        return res;
    }

    if (memcmp(kappa32, computed, 32) != 0) {
        return PRISMMP_ERR_CARRIER_INVALID;
    }

    return PRISMMP_SUCCESS;
}
