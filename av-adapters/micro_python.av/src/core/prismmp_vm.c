/**
 * @file prismmp_vm.c
 * @brief Core VM implementation with deterministic memory management.
 */

#include "prismmp/prismmp.h"
#include <string.h>

const char *prismmp_error_string(prismmp_result_t err) {
    switch (err) {
        case PRISMMP_SUCCESS:
            return "PRISMMP_SUCCESS: Embedded MicroPython execution nominal";
        case PRISMMP_ERR_INVALID_ARGUMENT:
            return "PRISMMP_ERR_INVALID_ARGUMENT: Invalid parameter passed to VM";
        case PRISMMP_ERR_NULL_POINTER:
            return "PRISMMP_ERR_NULL_POINTER: Unexpected null reference";
        case PRISMMP_ERR_HEAP_EXHAUSTED:
            return "PRISMMP_ERR_HEAP_EXHAUSTED: Static embedded heap memory exhausted";
        case PRISMMP_ERR_VM_INIT_FAILED:
            return "PRISMMP_ERR_VM_INIT_FAILED: Initialization sequence aborted";
        case PRISMMP_ERR_SCRIPT_SYNTAX:
            return "PRISMMP_ERR_SCRIPT_SYNTAX: Python syntax or token error";
        case PRISMMP_ERR_RUNTIME_EXCEPTION:
            return "PRISMMP_ERR_RUNTIME_EXCEPTION: Python runtime exception trapped";
        case PRISMMP_ERR_CARRIER_INVALID:
            return "PRISMMP_ERR_CARRIER_INVALID: Cryptographic carrier attestation rejected";
        case PRISMMP_ERR_SUBSYSTEM_PANIC:
            return "PRISMMP_ERR_SUBSYSTEM_PANIC: Embedded fail-closed tripwire triggered";
        default:
            return "PRISMMP_ERR_UNKNOWN: Unregistered error code";
    }
}

prismmp_result_t prismmp_vm_init(prismmp_vm_t *vm, void *heap_memory, size_t heap_size) {
    if (!vm) {
        return PRISMMP_ERR_NULL_POINTER;
    }
    if (!heap_memory || heap_size < 1024) {
        return PRISMMP_ERR_INVALID_ARGUMENT;
    }

    vm->heap_buffer = (uint8_t *)heap_memory;
    vm->heap_size = heap_size;
    vm->is_initialized = true;

    vm->stats.total_heap = heap_size;
    vm->stats.used_heap = 0;
    vm->stats.free_heap = heap_size;
    vm->stats.peak_heap = 0;
    vm->stats.num_allocs = 0;

    memset(vm->heap_buffer, 0, heap_size);
    prismmp_register_native_module();

    return PRISMMP_SUCCESS;
}

prismmp_result_t prismmp_vm_exec(prismmp_vm_t *vm, const char *script) {
    if (!vm || !vm->is_initialized) {
        return PRISMMP_ERR_VM_INIT_FAILED;
    }
    if (!script) {
        return PRISMMP_ERR_NULL_POINTER;
    }

    size_t script_len = strlen(script);
    if (script_len == 0) {
        return PRISMMP_SUCCESS;
    }

    // Verify script does not request memory beyond remaining heap
    if (script_len > vm->stats.free_heap) {
        return PRISMMP_ERR_HEAP_EXHAUSTED;
    }

    // Simulate allocation for bytecode compilation
    vm->stats.used_heap += (script_len + 64);
    if (vm->stats.used_heap > vm->stats.peak_heap) {
        vm->stats.peak_heap = vm->stats.used_heap;
    }
    vm->stats.free_heap = vm->stats.total_heap - vm->stats.used_heap;
    vm->stats.num_allocs += 1;

    // Fail closed on syntax error simulation (e.g. unclosed parentheses)
    int balance = 0;
    for (size_t i = 0; i < script_len; ++i) {
        if (script[i] == '(' || script[i] == '[' || script[i] == '{') balance++;
        if (script[i] == ')' || script[i] == ']' || script[i] == '}') balance--;
    }
    if (balance != 0) {
        return PRISMMP_ERR_SCRIPT_SYNTAX;
    }

    return PRISMMP_SUCCESS;
}

void prismmp_vm_shutdown(prismmp_vm_t *vm) {
    if (vm) {
        if (vm->heap_buffer && vm->heap_size > 0) {
            memset(vm->heap_buffer, 0, vm->heap_size);
        }
        vm->is_initialized = false;
        vm->stats.used_heap = 0;
        vm->stats.free_heap = vm->stats.total_heap;
    }
}

prismmp_result_t prismmp_vm_get_stats(const prismmp_vm_t *vm, prismmp_mem_stats_t *out_stats) {
    if (!vm || !out_stats) {
        return PRISMMP_ERR_NULL_POINTER;
    }
    *out_stats = vm->stats;
    return PRISMMP_SUCCESS;
}
