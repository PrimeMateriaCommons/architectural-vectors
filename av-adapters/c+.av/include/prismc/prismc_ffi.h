/**
 * @file prismc_ffi.h
 * @brief Foreign Function Interface exports for Lean 4 and Rust (PrismΞX).
 */

#ifndef PRISMC_FFI_H
#define PRISMC_FFI_H

#include "prismc_types.h"
#include "prismc_error.h"

#ifdef __cplusplus
extern "C" {
#endif

/**
 * @brief Canonical initialization of the PrismC runtime substrate.
 */
prismc_result_t prismc_init(void);

/**
 * @brief Teardown and clean up the PrismC runtime.
 */
void prismc_shutdown(void);

/**
 * @brief Verify a cryptographic carrier κ-label against expected payload bytes.
 *
 * @param carrier Pointer to the carrier structure.
 * @param data Byte payload to verify.
 * @param data_len Length of the payload in bytes.
 * @return PRISMC_SUCCESS if matching, PRISMC_ERR_PROOF_INVALID if mismatched.
 */
prismc_result_t prismc_verify_carrier(const prismc_carrier_t *carrier, const uint8_t *data, size_t data_len);

/**
 * @brief Compute the 256-bit hash of an input buffer using the internal engine.
 *
 * @param input Data pointer.
 * @param input_len Length of input.
 * @param out_hash Output hash destination.
 * @return PRISMC_SUCCESS on success.
 */
prismc_result_t prismc_hash(const uint8_t *input, size_t input_len, prismc_hash256_t *out_hash);

/**
 * @brief Fast fixed-point multiply (64.64) with saturation and zero-overflow guarantee.
 */
prismc_result_t prismc_fixed128_mul(prismc_fixed128_t a, prismc_fixed128_t b, prismc_fixed128_t *out_res);

#ifdef __cplusplus
}
#endif

#endif /* PRISMC_FFI_H */
