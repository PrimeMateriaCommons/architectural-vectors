#include "prismndk/prismndk.h"
#include <stdio.h>
#include <assert.h>
#include <string.h>

// Forward declare JNI functions
jint Java_org_prismex_ndk_PrismNative_nativeInit(void);
void Java_org_prismex_ndk_PrismNative_nativeShutdown(void);
jint Java_org_prismex_ndk_PrismNative_nativeCheckContractivity(jlong current_entropy, jlong proposed_entropy);
jint Java_org_prismex_ndk_PrismNative_nativeVerifyCarrier(const uint8_t *kappa32, const uint8_t *payload, jint len);
jint Java_org_prismex_ndk_PrismNative_nativeHash(const uint8_t *data, jint len, uint8_t *out32);

void test_error_model(void) {
    printf("🧪 Testing PrismNDK Error Model (Rule R5)...\n");
    assert(prismndk_error_string(PRISMNDK_SUCCESS) != NULL);
    assert(strstr(prismndk_error_string(PRISMNDK_ERR_CONTRACTIVITY_VIOLATION), "CONTRACTIVITY") != NULL);
    printf("   ✅ Diagnostic strings passed.\n");
}

void test_contractivity_enclave(void) {
    printf("🧪 Testing Mobile Contractivity Enclave...\n");
    assert(Java_org_prismex_ndk_PrismNative_nativeInit() == PRISMNDK_SUCCESS);

    // Test nominal contractivity (within +1000 limit)
    jint ok = Java_org_prismex_ndk_PrismNative_nativeCheckContractivity(5000, 5500);
    assert(ok == PRISMNDK_SUCCESS);

    // Test breach of contractivity (> +1000 limit)
    jint err = Java_org_prismex_ndk_PrismNative_nativeCheckContractivity(5000, 7000);
    assert(err == PRISMNDK_ERR_CONTRACTIVITY_VIOLATION);

    printf("   ✅ Contractivity bounds passed.\n");
}

void test_jni_carrier_verification(void) {
    printf("🧪 Testing JNI Mobile Carrier Attestation...\n");
    const char *telemetry = "Android::DeviceSensor::Attestation::001";
    jint len = (jint)strlen(telemetry);

    uint8_t hash[32];
    assert(Java_org_prismex_ndk_PrismNative_nativeHash((const uint8_t *)telemetry, len, hash) == PRISMNDK_SUCCESS);

    // Nominal verification passes
    assert(Java_org_prismex_ndk_PrismNative_nativeVerifyCarrier(hash, (const uint8_t *)telemetry, len) == PRISMNDK_SUCCESS);

    // Tampered payload fails closed
    const char *tampered = "Android::DeviceSensor::Attestation::001_TAMPERED";
    assert(Java_org_prismex_ndk_PrismNative_nativeVerifyCarrier(hash, (const uint8_t *)tampered, (jint)strlen(tampered)) == PRISMNDK_ERR_CARRIER_INVALID);

    Java_org_prismex_ndk_PrismNative_nativeShutdown();
    printf("   ✅ JNI carrier attestation passed.\n");
}

int main(void) {
    printf("===================================================\n");
    printf("🚀 PrismNDK Subsystem Unit & Safety Tests\n");
    printf("===================================================\n");

    test_error_model();
    test_contractivity_enclave();
    test_jni_carrier_verification();

    printf("===================================================\n");
    printf("✨ All PrismNDK Tests PASSED!\n");
    printf("===================================================\n");
    return 0;
}
