/**
 * @file prismc_rust.c
 * @brief Rust / PrismΞX C-ABI export wrappers.
 */

#include "prismc/prismc.h"

// Explicit extern "C" functions for Rust bindgen / FFI

uint32_t prismc_rs_init(void) {
    return (uint32_t)prismc_init();
}

void prismc_rs_shutdown(void) {
    prismc_shutdown();
}

uint32_t prismc_rs_hash(const uint8_t *input, size_t input_len, uint8_t *out_bytes32) {
    if (!out_bytes32) {
        return (uint32_t)PRISMC_ERR_NULL_POINTER;
    }
    prismc_hash256_t h;
    prismc_result_t res = prismc_hash(input, input_len, &h);
    if (res == PRISMC_SUCCESS) {
        for (int i = 0; i < 32; ++i) {
            out_bytes32[i] = h.bytes[i];
        }
    }
    return (uint32_t)res;
}

uint32_t prismc_rs_verify(const uint8_t *kappa32, const uint8_t *payload, size_t payload_len) {
    if (!kappa32) {
        return (uint32_t)PRISMC_ERR_NULL_POINTER;
    }
    prismc_carrier_t carrier;
    for (int i = 0; i < 32; ++i) {
        carrier.kappa_label.bytes[i] = kappa32[i];
    }
    carrier.entropy_bound = 0;
    carrier.flags = 0;
    carrier.reserved = 0;

    return (uint32_t)prismc_verify_carrier(&carrier, payload, payload_len);
}

const char *prismc_rs_error_str(uint32_t code) {
    return prismc_error_string((prismc_result_t)code);
}
