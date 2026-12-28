#include "prismmp/prismmp.h"
#include <stdio.h>
#include <assert.h>
#include <string.h>

void test_error_diagnostics(void) {
    printf("🧪 Testing PrismMP Error Model (Rule R5)...\n");
    assert(prismmp_error_string(PRISMMP_SUCCESS) != NULL);
    assert(strstr(prismmp_error_string(PRISMMP_ERR_HEAP_EXHAUSTED), "HEAP_EXHAUSTED") != NULL);
    assert(strstr(prismmp_error_string(PRISMMP_ERR_CARRIER_INVALID), "CARRIER_INVALID") != NULL);
    printf("   ✅ Diagnostic strings passed.\n");
}

void test_vm_lifecycle_and_heap(void) {
    printf("🧪 Testing MicroPython Bounded VM Heap Allocation...\n");
    uint8_t heap[4096];
    prismmp_vm_t vm;

    assert(prismmp_vm_init(&vm, heap, sizeof(heap)) == PRISMMP_SUCCESS);

    prismmp_mem_stats_t stats;
    assert(prismmp_vm_get_stats(&vm, &stats) == PRISMMP_SUCCESS);
    assert(stats.total_heap == 4096);
    assert(stats.free_heap == 4096);
    assert(stats.used_heap == 0);

    // Execute valid embedded script
    const char *script = "import prismmp\nprint('Edge sensor active')\n";
    assert(prismmp_vm_exec(&vm, script) == PRISMMP_SUCCESS);

    assert(prismmp_vm_get_stats(&vm, &stats) == PRISMMP_SUCCESS);
    assert(stats.used_heap > 0);
    assert(stats.free_heap < stats.total_heap);

    // Test syntax error trapping
    const char *bad_script = "def invalid_func(: return 1";
    assert(prismmp_vm_exec(&vm, bad_script) == PRISMMP_ERR_SCRIPT_SYNTAX);

    prismmp_vm_shutdown(&vm);
    printf("   ✅ VM lifecycle and bounded heap passed.\n");
}

void test_native_carrier_module(void) {
    printf("🧪 Testing modprismmp Carrier Attestation...\n");
    const char *payload = "PrismEX::EdgeSensor::Data::001";
    size_t len = strlen(payload);

    uint8_t hash[32];
    assert(prismmp_mod_hash((const uint8_t *)payload, len, hash) == PRISMMP_SUCCESS);

    // Valid carrier attestation passes
    assert(prismmp_mod_verify_carrier(hash, (const uint8_t *)payload, len) == PRISMMP_SUCCESS);

    // Tampered payload fails closed
    const char *tampered = "PrismEX::EdgeSensor::Data::001_CORRUPTED";
    assert(prismmp_mod_verify_carrier(hash, (const uint8_t *)tampered, strlen(tampered)) == PRISMMP_ERR_CARRIER_INVALID);
    printf("   ✅ Native carrier attestation passed.\n");
}

int main(void) {
    printf("===================================================\n");
    printf("🚀 PrismMP Subsystem Unit & Verification Tests\n");
    printf("===================================================\n");

    test_error_diagnostics();
    test_vm_lifecycle_and_heap();
    test_native_carrier_module();

    printf("===================================================\n");
    printf("✨ All PrismMP Tests PASSED!\n");
    printf("===================================================\n");
    return 0;
}
