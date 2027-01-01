#include <jni.h>
#include "dev_corebridge_TextScores_Native.h"
#include <stdlib.h>
#include "text_core.h"

/* Do not hold any Java heap pointer during native work or a worker call. */
JNIEXPORT jint JNICALL Java_dev_corebridge_TextScores_00024Native_score(
    JNIEnv *env, jclass type, jint op, jstring a, jstring b) {
    (void)type;
    if (!a || !b) return TC_INVALID;
    jsize n = (*env)->GetStringLength(env, a);
    jsize m = (*env)->GetStringLength(env, b);
    if (n < 0 || m < 0 || n > TC_MAX_UNITS || m > TC_MAX_UNITS) return TC_LIMIT;
    jchar *buf = malloc(((size_t)n + (size_t)m + 1u) * sizeof *buf);
    if (!buf) return TC_INTERNAL;
    int result = TC_INTERNAL;
    if (n) (*env)->GetStringRegion(env, a, 0, n, buf);
    if ((*env)->ExceptionCheck(env)) goto finish;
    if (m) (*env)->GetStringRegion(env, b, 0, m, buf+n);
    if ((*env)->ExceptionCheck(env)) goto finish;
    result = tc_u16_v1((uint32_t)op, buf, (size_t)n, buf+n, (size_t)m);
finish:
    free(buf);
    return result;
}
