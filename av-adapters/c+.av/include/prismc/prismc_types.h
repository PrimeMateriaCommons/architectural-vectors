/**
 * @file prismc_types.h
 * @brief Core types and fixed-width representations for the PrismC subsystem.
 *
 * Conforms to SPEC.md §27.2 and repository governance rules (Rules R1-R10).
 */

#ifndef PRISMC_TYPES_H
#define PRISMC_TYPES_H

#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * @brief 256-bit cryptographic digest or carrier label (κ-label).
 */
typedef struct {
    uint8_t bytes[32];
} prismc_hash256_t;

/**
 * @brief Canonical UOR Carrier identifier representation.
 */
typedef struct {
    prismc_hash256_t kappa_label;
    uint64_t entropy_bound;
    uint32_t flags;
    uint32_t reserved;
} prismc_carrier_t;

/**
 * @brief Fixed-point 64.64 decimal scalar for deterministic arithmetic.
 */
typedef struct {
    int64_t integer_part;
    uint64_t fractional_part;
} prismc_fixed128_t;

/**
 * @brief Standardized memory span (pointer + length).
 */
typedef struct {
    const uint8_t *data;
    size_t length;
} prismc_bytes_t;

/**
 * @brief Mutable byte slice.
 */
typedef struct {
    uint8_t *data;
    size_t length;
    size_t capacity;
} prismc_mut_bytes_t;

#ifdef __cplusplus
}
#endif

#endif /* PRISMC_TYPES_H */
