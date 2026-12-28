/**
 * @file prismndk_jni.c
 * @brief Android JNI interface bindings for Kotlin/Java apps.
 *
 * Package signature: org.prismex.ndk.PrismNative
 */

#include "prismndk/prismndk.h"

// JNI Function Export Signatures
// Java_org_prismex_ndk_PrismNative_nativeInit
jint Java_org_prismex_ndk_PrismNative_nativeInit(void) {
    return (jint)prismndk_enclave_init();
}

// Java_org_prismex_ndk_PrismNative_nativeShutdown
void Java_org_prismex_ndk_PrismNative_nativeShutdown(void) {
    prismndk_enclave_shutdown();
}

// Java_org_prismex_ndk_PrismNative_nativeCheckContractivity
jint Java_org_prismex_ndk_PrismNative_nativeCheckContractivity(jlong current_entropy, jlong proposed_entropy) {
    return (jint)prismndk_enclave_check_contractivity((uint64_t)current_entropy, (uint64_t)proposed_entropy);
}

// Java_org_prismex_ndk_PrismNative_nativeVerifyCarrier
jint Java_org_prismex_ndk_PrismNative_nativeVerifyCarrier(const uint8_t *kappa32, const uint8_t *payload, jint len) {
    if (!kappa32 || !payload || len < 0) {
        return (jint)PRISMNDK_ERR_INVALID_ARGUMENT;
    }
    return (jint)prismndk_enclave_verify_carrier(kappa32, payload, (size_t)len);
}

// Java_org_prismex_ndk_PrismNative_nativeHash
jint Java_org_prismex_ndk_PrismNative_nativeHash(const uint8_t *data, jint len, uint8_t *out32) {
    if (!data || !out32 || len < 0) {
        return (jint)PRISMNDK_ERR_INVALID_ARGUMENT;
    }
    return (jint)prismndk_enclave_hash(data, (size_t)len, out32);
}
