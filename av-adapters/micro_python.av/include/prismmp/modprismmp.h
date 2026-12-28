/**
 * @file modprismmp.h
 * @brief Native built-in C-module interface for MicroPython scripts.
 */

#ifndef MODPRISMMP_H
#define MODPRISMMP_H

#include "prismmp_types.h"

#ifdef __cplusplus
extern "C" {
#endif

/**
 * @brief Register the 'prismmp' built-in module into the runtime namespace.
 */
prismmp_result_t prismmp_register_native_module(void);

/**
 * @brief Direct invocation of carrier verification algorithm.
 */
prismmp_result_t prismmp_mod_verify_carrier(const uint8_t *kappa32, const uint8_t *payload, size_t len);

/**
 * @brief 256-bit cryptographic digest.
 */
prismmp_result_t prismmp_mod_hash(const uint8_t *data, size_t len, uint8_t *out32);

#ifdef __cplusplus
}
#endif

#endif /* MODPRISMMP_H */
