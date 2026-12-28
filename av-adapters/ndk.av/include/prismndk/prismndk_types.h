/**
 * @file prismndk_types.h
 * @brief Types, JNI primitives, and closed diagnostic codes for PrismNDK.
 */

#ifndef PRISMNDK_TYPES_H
#define PRISMNDK_TYPES_H

#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

// Standard JNI Primitive Type definitions for standalone & embedded NDK builds
typedef uint8_t   jboolean;
typedef int8_t    jbyte;
typedef uint16_t  jchar;
typedef int16_t   jshort;
typedef int32_t   jint;
typedef int64_t   jlong;
typedef float     jfloat;
typedef double    jdouble;
typedef void*     jobject;
typedef jobject   jclass;
typedef jobject   jstring;
typedef jobject   jarray;
typedef jarray    jbyteArray;

#define JNI_FALSE 0
#define JNI_TRUE  1
#define JNI_OK    0
#define JNI_ERR   (-1)

/**
 * @brief Closed error codes conforming to Rule R5.
 */
typedef enum {
    PRISMNDK_SUCCESS                        = 0,
    PRISMNDK_ERR_INVALID_ARGUMENT           = 6001,
    PRISMNDK_ERR_NULL_POINTER               = 6002,
    PRISMNDK_ERR_ENCLAVE_NOT_INITIALIZED    = 6003,
    PRISMNDK_ERR_CONTRACTIVITY_VIOLATION    = 6004,
    PRISMNDK_ERR_CARRIER_INVALID            = 6005,
    PRISMNDK_ERR_CARRIER_TAMPERED           = 6006,
    PRISMNDK_ERR_JNI_BRIDGE_FAULT           = 6007,
    PRISMNDK_ERR_SUBSYSTEM_PANIC            = 6999
} prismndk_result_t;

const char *prismndk_error_string(prismndk_result_t err);

#ifdef __cplusplus
}
#endif

#endif /* PRISMNDK_TYPES_H */
