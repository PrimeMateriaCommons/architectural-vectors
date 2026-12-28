/**
 * @file prismc_arena.h
 * @brief Formally bounded region/arena memory allocator.
 *
 * Enforces memory safety: zero raw malloc/free calls in production logic.
 */

#ifndef PRISMC_ARENA_H
#define PRISMC_ARENA_H

#include <stddef.h>
#include <stdint.h>
#include "prismc_error.h"

#ifdef __cplusplus
extern "C" {
#endif

/**
 * @brief Bounded memory arena structure.
 */
typedef struct {
    uint8_t *buffer;
    size_t capacity;
    size_t offset;
    size_t high_watermark;
} prismc_arena_t;

/**
 * @brief Initialize a memory arena backed by an external buffer.
 *
 * @param arena Pointer to the arena to initialize.
 * @param buffer Pre-allocated memory backing the arena.
 * @param capacity Maximum capacity in bytes.
 * @return PRISMC_SUCCESS on success, or error code.
 */
prismc_result_t prismc_arena_init(prismc_arena_t *arena, void *buffer, size_t capacity);

/**
 * @brief Allocate an aligned block of memory from the arena.
 *
 * @param arena Pointer to the arena.
 * @param size Number of bytes requested.
 * @param alignment Alignment boundary (must be a power of 2).
 * @param out_ptr Pointer receiving the allocated memory address.
 * @return PRISMC_SUCCESS on success, PRISMC_ERR_ARENA_EXHAUSTED if capacity reached.
 */
prismc_result_t prismc_arena_alloc(prismc_arena_t *arena, size_t size, size_t alignment, void **out_ptr);

/**
 * @brief Reset the arena, reclaiming all allocated memory instantly.
 *
 * @param arena Pointer to the arena.
 * @return PRISMC_SUCCESS on success.
 */
prismc_result_t prismc_arena_reset(prismc_arena_t *arena);

/**
 * @brief Query remaining available bytes in the arena.
 */
size_t prismc_arena_available(const prismc_arena_t *arena);

#ifdef __cplusplus
}
#endif

#endif /* PRISMC_ARENA_H */
