/**
 * @file prismndk_enclave.h
 * @brief Android on-device safety enclave and contractivity monitor.
 */

#ifndef PRISMNDK_ENCLAVE_H
#define PRISMNDK_ENCLAVE_H

#include "prismndk_types.h"

#ifdef __cplusplus
extern "C" {
#endif

/**
 * @brief Initialize the Android mobile safety enclave.
 */
prismndk_result_t prismndk_enclave_init(void);

/**
 * @brief Teardown the mobile enclave and wipe sensitive state.
 */
void prismndk_enclave_shutdown(void);

/**
 * @brief Evaluate whether a proposed local state mutation maintains contractivity.
 *
 * Enforces r(Lambda) >= 1 - epsilon locally on device without cloud roundtrips.
 *
 * @param current_entropy Fixed-point scalar (64.64).
 * @param proposed_entropy Fixed-point scalar (64.64).
 * @return PRISMNDK_SUCCESS if contractive, PRISMNDK_ERR_CONTRACTIVITY_VIOLATION otherwise.
 */
prismndk_result_t prismndk_enclave_check_contractivity(uint64_t current_entropy, uint64_t proposed_entropy);

/**
 * @brief Verify cryptographic carrier κ-label on mobile hardware.
 *
 * @param kappa32 32-byte expected digest.
 * @param payload Payload byte buffer.
 * @param len Length in bytes.
 * @return PRISMNDK_SUCCESS if valid, error code if mismatched.
 */
prismndk_result_t prismndk_enclave_verify_carrier(const uint8_t *kappa32, const uint8_t *payload, size_t len);

/**
 * @brief Deterministic 256-bit carrier hash computation.
 */
prismndk_result_t prismndk_enclave_hash(const uint8_t *data, size_t len, uint8_t *out32);

#ifdef __cplusplus
}
#endif

#endif /* PRISMNDK_ENCLAVE_H */
