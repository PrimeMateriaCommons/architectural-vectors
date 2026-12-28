/**
 * @file prismc_lean.c
 * @brief Lean 4 FFI extern bindings.
 */

#include "prismc/prismc.h"
#include <lean/lean.h>
#include <string.h>

/**
 * @brief Lean 4 extern: prismc_lean_hash(s : String) : ByteArray
 */
LEAN_EXPORT lean_obj_res prismc_lean_hash(b_lean_obj_arg str) {
    const char *cstr = lean_string_cstr(str);
    size_t len = lean_string_size(str) - 1;

    prismc_hash256_t hash;
    prismc_hash((const uint8_t *)cstr, len, &hash);

    lean_object *byte_array = lean_alloc_sarray(1, 32, 32);
    memcpy(lean_sarray_cptr(byte_array), hash.bytes, 32);
    return byte_array;
}

/**
 * @brief Lean 4 extern: prismc_lean_verify(kappa : ByteArray, payload : ByteArray) : UInt32
 */
LEAN_EXPORT uint32_t prismc_lean_verify(b_lean_obj_arg kappa, b_lean_obj_arg payload) {
    if (lean_sarray_size(kappa) != 32) {
        return (uint32_t)PRISMC_ERR_INVALID_ARGUMENT;
    }

    prismc_carrier_t carrier;
    memcpy(carrier.kappa_label.bytes, lean_sarray_cptr(kappa), 32);
    carrier.entropy_bound = 1000000;
    carrier.flags = 0;
    carrier.reserved = 0;

    const uint8_t *data = lean_sarray_cptr(payload);
    size_t len = lean_sarray_size(payload);

    return (uint32_t)prismc_verify_carrier(&carrier, data, len);
}
