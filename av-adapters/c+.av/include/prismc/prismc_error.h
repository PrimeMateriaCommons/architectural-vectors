/**
 * @file prismc_error.h
 * @brief Closed error model diagnostics for PrismC.
 *
 * Implements SPEC.md §27.2 Rule R5: Every public failure is registered and
 * emitted through the closed error model; operations fail closed, never panic.
 */

#ifndef PRISMC_ERROR_H
#define PRISMC_ERROR_H

#include <stdint.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * @brief Closed diagnostic result codes.
 */
typedef enum {
    PRISMC_SUCCESS                  = 0,
    PRISMC_ERR_INVALID_ARGUMENT     = 1001,
    PRISMC_ERR_NULL_POINTER         = 1002,
    PRISMC_ERR_OUT_OF_BOUNDS        = 1003,
    PRISMC_ERR_OUT_OF_MEMORY        = 1004,
    PRISMC_ERR_ARENA_EXHAUSTED      = 1005,
    PRISMC_ERR_PROOF_DRIFT          = 2001,
    PRISMC_ERR_PROOF_INVALID        = 2002,
    PRISMC_ERR_PROOF_MISSING        = 2003,
    PRISMC_ERR_ABI_MISMATCH         = 3001,
    PRISMC_ERR_LEAN_ALLOC_FAILED    = 3002,
    PRISMC_ERR_VERIFICATION_FAILED  = 4001,
    PRISMC_ERR_SUBSYSTEM_PANIC      = 9999
} prismc_result_t;

/**
 * @brief Return a human-readable, constant error message for a diagnostic code.
 *
 * @param err The diagnostic result code.
 * @return const char* Constant static error string.
 */
const char *prismc_error_string(prismc_result_t err);

/**
 * @brief Checks if a result code indicates nominal success.
 */
static inline bool prismc_is_ok(prismc_result_t res) {
    return res == PRISMC_SUCCESS;
}

/**
 * @brief Checks if a result code indicates failure.
 */
static inline bool prismc_is_err(prismc_result_t res) {
    return res != PRISMC_SUCCESS;
}

#ifdef __cplusplus
}
#endif

#endif /* PRISMC_ERROR_H */
