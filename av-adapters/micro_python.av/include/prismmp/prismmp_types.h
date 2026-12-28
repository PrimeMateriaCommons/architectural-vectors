/**
 * @file prismmp_types.h
 * @brief Core types and diagnostic error codes for PrismMP.
 */

#ifndef PRISMMP_TYPES_H
#define PRISMMP_TYPES_H

#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * @brief Closed error codes conforming to Rule R5.
 */
typedef enum {
    PRISMMP_SUCCESS                = 0,
    PRISMMP_ERR_INVALID_ARGUMENT   = 5001,
    PRISMMP_ERR_NULL_POINTER       = 5002,
    PRISMMP_ERR_HEAP_EXHAUSTED     = 5003,
    PRISMMP_ERR_VM_INIT_FAILED     = 5004,
    PRISMMP_ERR_SCRIPT_SYNTAX      = 5005,
    PRISMMP_ERR_RUNTIME_EXCEPTION  = 5006,
    PRISMMP_ERR_CARRIER_INVALID    = 5007,
    PRISMMP_ERR_SUBSYSTEM_PANIC    = 5999
} prismmp_result_t;

/**
 * @brief Return a human-readable diagnostic description.
 */
const char *prismmp_error_string(prismmp_result_t err);

/**
 * @brief Memory pool statistics for audit and telemetry.
 */
typedef struct {
    size_t total_heap;
    size_t used_heap;
    size_t free_heap;
    size_t peak_heap;
    uint32_t num_allocs;
} prismmp_mem_stats_t;

#ifdef __cplusplus
}
#endif

#endif /* PRISMMP_TYPES_H */
