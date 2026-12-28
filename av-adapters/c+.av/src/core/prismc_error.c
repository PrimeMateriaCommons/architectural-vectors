/**
 * @file prismc_error.c
 * @brief Error registry mapping and descriptions for PrismC.
 */

#include "prismc/prismc_error.h"

const char *prismc_error_string(prismc_result_t err) {
    switch (err) {
        case PRISMC_SUCCESS:
            return "PRISMC_SUCCESS: Operation completed nominally";
        case PRISMC_ERR_INVALID_ARGUMENT:
            return "PRISMC_ERR_INVALID_ARGUMENT: Argument validation failed";
        case PRISMC_ERR_NULL_POINTER:
            return "PRISMC_ERR_NULL_POINTER: Null pointer passed to invariant function";
        case PRISMC_ERR_OUT_OF_BOUNDS:
            return "PRISMC_ERR_OUT_OF_BOUNDS: Buffer index or length exceeded limit";
        case PRISMC_ERR_OUT_OF_MEMORY:
            return "PRISMC_ERR_OUT_OF_MEMORY: Host system memory exhausted";
        case PRISMC_ERR_ARENA_EXHAUSTED:
            return "PRISMC_ERR_ARENA_EXHAUSTED: Static memory arena capacity reached";
        case PRISMC_ERR_PROOF_DRIFT:
            return "PRISMC_ERR_PROOF_DRIFT: State verification detected invariant drift";
        case PRISMC_ERR_PROOF_INVALID:
            return "PRISMC_ERR_PROOF_INVALID: Cryptographic proof or signature verification failed";
        case PRISMC_ERR_PROOF_MISSING:
            return "PRISMC_ERR_PROOF_MISSING: Mandatory formal proof token was omitted";
        case PRISMC_ERR_ABI_MISMATCH:
            return "PRISMC_ERR_ABI_MISMATCH: FFI calling convention or struct layout mismatch";
        case PRISMC_ERR_LEAN_ALLOC_FAILED:
            return "PRISMC_ERR_LEAN_ALLOC_FAILED: Failed to allocate Lean runtime object";
        case PRISMC_ERR_VERIFICATION_FAILED:
            return "PRISMC_ERR_VERIFICATION_FAILED: Formal verification assertion failed";
        case PRISMC_ERR_SUBSYSTEM_PANIC:
            return "PRISMC_ERR_SUBSYSTEM_PANIC: Critical fail-closed boundary triggered";
        default:
            return "PRISMC_ERR_UNKNOWN: Unregistered error code";
    }
}
