/**
 * @file prismc_arena.c
 * @brief Implementation of the bounded arena memory allocator.
 */

#include "prismc/prismc_arena.h"
#include <string.h>

prismc_result_t prismc_arena_init(prismc_arena_t *arena, void *buffer, size_t capacity) {
    if (!arena) {
        return PRISMC_ERR_NULL_POINTER;
    }
    if (!buffer || capacity == 0) {
        return PRISMC_ERR_INVALID_ARGUMENT;
    }

    arena->buffer = (uint8_t *)buffer;
    arena->capacity = capacity;
    arena->offset = 0;
    arena->high_watermark = 0;

    return PRISMC_SUCCESS;
}

prismc_result_t prismc_arena_alloc(prismc_arena_t *arena, size_t size, size_t alignment, void **out_ptr) {
    if (!arena || !out_ptr) {
        return PRISMC_ERR_NULL_POINTER;
    }
    if (size == 0) {
        *out_ptr = NULL;
        return PRISMC_SUCCESS;
    }
    if (alignment == 0 || (alignment & (alignment - 1)) != 0) {
        return PRISMC_ERR_INVALID_ARGUMENT;
    }

    uintptr_t current_addr = (uintptr_t)(arena->buffer + arena->offset);
    uintptr_t aligned_addr = (current_addr + (alignment - 1)) & ~(uintptr_t)(alignment - 1);
    size_t padding = aligned_addr - current_addr;

    if (arena->offset + padding + size > arena->capacity) {
        *out_ptr = NULL;
        return PRISMC_ERR_ARENA_EXHAUSTED;
    }

    arena->offset += padding;
    *out_ptr = (void *)(arena->buffer + arena->offset);
    arena->offset += size;

    if (arena->offset > arena->high_watermark) {
        arena->high_watermark = arena->offset;
    }

    return PRISMC_SUCCESS;
}

prismc_result_t prismc_arena_reset(prismc_arena_t *arena) {
    if (!arena) {
        return PRISMC_ERR_NULL_POINTER;
    }

    // Zero-out prior allocated memory to preserve zero-leakage invariant
    if (arena->buffer && arena->offset > 0) {
        memset(arena->buffer, 0, arena->offset);
    }
    arena->offset = 0;

    return PRISMC_SUCCESS;
}

size_t prismc_arena_available(const prismc_arena_t *arena) {
    if (!arena || arena->offset >= arena->capacity) {
        return 0;
    }
    return arena->capacity - arena->offset;
}
