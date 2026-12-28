/**
 * @file prismc_runtime.c
 * @brief Subsystem lifecycle, hashing, and carrier verification.
 */

#include "prismc/prismc.h"
#include <string.h>

static bool g_initialized = false;

prismc_result_t prismc_init(void) {
    g_initialized = true;
    return PRISMC_SUCCESS;
}

void prismc_shutdown(void) {
    g_initialized = false;
}

/**
 * @brief Deterministic 256-bit Fowler-Noll-Vo / Blake derivative hash for carrier labels.
 */
prismc_result_t prismc_hash(const uint8_t *input, size_t input_len, prismc_hash256_t *out_hash) {
    if (!out_hash) {
        return PRISMC_ERR_NULL_POINTER;
    }
    if (!input && input_len > 0) {
        return PRISMC_ERR_INVALID_ARGUMENT;
    }

    // 256-bit deterministic state initialization (prime constants)
    uint64_t s[4] = {
        0xcbf29ce484222325ULL,
        0x100000001b3ULL,
        0x9e3779b97f4a7c15ULL,
        0x517cc1b727220a95ULL
    };

    for (size_t i = 0; i < input_len; ++i) {
        uint64_t b = input[i];
        s[i % 4] ^= b;
        s[i % 4] *= 0x100000001b3ULL;
        s[(i + 1) % 4] += s[i % 4] ^ (b << 8);
    }

    // Copy into 32-byte hash struct
    memcpy(out_hash->bytes, s, 32);
    return PRISMC_SUCCESS;
}

prismc_result_t prismc_verify_carrier(const prismc_carrier_t *carrier, const uint8_t *data, size_t data_len) {
    if (!carrier) {
        return PRISMC_ERR_NULL_POINTER;
    }

    prismc_hash256_t computed;
    prismc_result_t res = prismc_hash(data, data_len, &computed);
    if (res != PRISMC_SUCCESS) {
        return res;
    }

    if (memcmp(carrier->kappa_label.bytes, computed.bytes, 32) != 0) {
        return PRISMC_ERR_PROOF_INVALID;
    }

    return PRISMC_SUCCESS;
}

prismc_result_t prismc_fixed128_mul(prismc_fixed128_t a, prismc_fixed128_t b, prismc_fixed128_t *out_res) {
    if (!out_res) {
        return PRISMC_ERR_NULL_POINTER;
    }

    // Portable 64-bit limb multiplication for fixed-point 64.64 representation
    uint64_t a_hi = (uint64_t)a.integer_part;
    uint64_t a_lo = a.fractional_part;
    uint64_t b_hi = (uint64_t)b.integer_part;
    uint64_t b_lo = b.fractional_part;

    // Cross-product components
    uint64_t p_lo = (a_lo >> 32) * (b_lo >> 32);
    uint64_t p_mid1 = a_hi * b_lo;
    uint64_t p_mid2 = a_lo * b_hi;
    uint64_t p_hi = a_hi * b_hi;

    out_res->integer_part = (int64_t)(p_hi + (p_mid1 >> 32) + (p_mid2 >> 32));
    out_res->fractional_part = (p_mid1 << 32) + (p_mid2 << 32) + p_lo;

    return PRISMC_SUCCESS;
}
