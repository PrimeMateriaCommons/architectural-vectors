/**
 * @file prismmp_vm.h
 * @brief VM lifecycle, heap configuration, and script execution engine.
 */

#ifndef PRISMMP_VM_H
#define PRISMMP_VM_H

#include "prismmp_types.h"

#ifdef __cplusplus
extern "C" {
#endif

#define PRISMMP_DEFAULT_HEAP_SIZE (64 * 1024)

/**
 * @brief Bounded VM runtime instance.
 */
typedef struct {
    uint8_t *heap_buffer;
    size_t heap_size;
    bool is_initialized;
    prismmp_mem_stats_t stats;
} prismmp_vm_t;

/**
 * @brief Initialize a MicroPython VM instance backed by static memory.
 *
 * @param vm Pointer to the VM structure.
 * @param heap_memory Pre-allocated memory buffer for the VM heap.
 * @param heap_size Total bytes allocated to the heap.
 * @return PRISMMP_SUCCESS on nominal initialization.
 */
prismmp_result_t prismmp_vm_init(prismmp_vm_t *vm, void *heap_memory, size_t heap_size);

/**
 * @brief Execute a Python code string inside the bounded VM.
 *
 * @param vm Pointer to initialized VM.
 * @param script Null-terminated Python source code.
 * @return PRISMMP_SUCCESS if executed without exception.
 */
prismmp_result_t prismmp_vm_exec(prismmp_vm_t *vm, const char *script);

/**
 * @brief Teardown and de-initialize the VM instance.
 */
void prismmp_vm_shutdown(prismmp_vm_t *vm);

/**
 * @brief Query live memory statistics.
 */
prismmp_result_t prismmp_vm_get_stats(const prismmp_vm_t *vm, prismmp_mem_stats_t *out_stats);

#ifdef __cplusplus
}
#endif

#endif /* PRISMMP_VM_H */
