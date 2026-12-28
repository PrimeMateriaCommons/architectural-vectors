#include "prismc/prismc.h"
#include <stdio.h>
#include <assert.h>
#include <string.h>

void test_error_model(void) {
    printf("🧪 Testing Closed Error Model...\n");
    assert(prismc_is_ok(PRISMC_SUCCESS));
    assert(prismc_is_err(PRISMC_ERR_ARENA_EXHAUSTED));
    assert(strstr(prismc_error_string(PRISMC_ERR_ARENA_EXHAUSTED), "ARENA_EXHAUSTED") != NULL);
    printf("   ✅ Error model passed.\n");
}

void test_arena_allocator(void) {
    printf("🧪 Testing Bounded Arena Allocator...\n");
    uint8_t memory[1024];
    prismc_arena_t arena;

    assert(prismc_arena_init(&arena, memory, sizeof(memory)) == PRISMC_SUCCESS);
    assert(prismc_arena_available(&arena) == 1024);

    void *ptr1 = NULL;
    assert(prismc_arena_alloc(&arena, 128, 8, &ptr1) == PRISMC_SUCCESS);
    assert(ptr1 != NULL);
    assert(((uintptr_t)ptr1 % 8) == 0);

    void *ptr2 = NULL;
    assert(prismc_arena_alloc(&arena, 256, 16, &ptr2) == PRISMC_SUCCESS);
    assert(ptr2 != NULL);
    assert(((uintptr_t)ptr2 % 16) == 0);

    // Test exhaustion behavior (fail-closed)
    void *ptr_overflow = NULL;
    prismc_result_t err = prismc_arena_alloc(&arena, 2048, 8, &ptr_overflow);
    assert(err == PRISMC_ERR_ARENA_EXHAUSTED);
    assert(ptr_overflow == NULL);

    // Test arena reset
    assert(prismc_arena_reset(&arena) == PRISMC_SUCCESS);
    assert(prismc_arena_available(&arena) == 1024);
    printf("   ✅ Arena allocator passed.\n");
}

void test_carrier_verification(void) {
    printf("🧪 Testing Carrier Verification & Hashing...\n");
    const char *payload = "PrismEX::Carrier::Attestation::v1";
    size_t len = strlen(payload);

    prismc_hash256_t hash;
    assert(prismc_hash((const uint8_t *)payload, len, &hash) == PRISMC_SUCCESS);

    prismc_carrier_t carrier;
    memcpy(carrier.kappa_label.bytes, hash.bytes, 32);
    carrier.entropy_bound = 1000;
    carrier.flags = 0;
    carrier.reserved = 0;

    // Nominal verification passes
    assert(prismc_verify_carrier(&carrier, (const uint8_t *)payload, len) == PRISMC_SUCCESS);

    // Tampered payload fails closed
    const char *tampered = "PrismEX::Carrier::Attestation::v1_tampered";
    assert(prismc_verify_carrier(&carrier, (const uint8_t *)tampered, strlen(tampered)) == PRISMC_ERR_PROOF_INVALID);
    printf("   ✅ Carrier verification passed.\n");
}

int main(void) {
    printf("=========================================\n");
    printf("🚀 PrismC Subsystem Unit & Safety Tests\n");
    printf("=========================================\n");

    assert(prismc_init() == PRISMC_SUCCESS);

    test_error_model();
    test_arena_allocator();
    test_carrier_verification();

    prismc_shutdown();

    printf("=========================================\n");
    printf("✨ All PrismC Unit Tests PASSED!\n");
    printf("=========================================\n");
    return 0;
}
