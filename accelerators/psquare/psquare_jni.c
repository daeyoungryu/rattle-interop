// SPDX-License-Identifier: MIT
#include "dev_rattleinterop_PSquare11.h"
#include "rattle_psquare.h"
static void reject(JNIEnv *env) {
    jclass exc = (*env)->FindClass(env, "java/lang/IllegalArgumentException");
    if (exc != NULL) (*env)->ThrowNew(env, exc, "Invalid percentile or observations");
}
static jdouble run(JNIEnv *env, jdoubleArray data, jdouble p, int once) {
    if (data == NULL) { reject(env); return 0; }
    jsize n = (*env)->GetArrayLength(env, data);
    if (n > 1000000) { reject(env); return 0; }
    jdouble *raw = n == 0 ? NULL : (*env)->GetDoubleArrayElements(env, data, NULL);
    if (n && !raw) return 0;
    double answer = 0;
    int32_t status = once ? rattle_psquare_once(raw, (size_t)n, p, &answer)
                          : rattle_psquare_v11(raw, (size_t)n, p, &answer);
    if (raw) (*env)->ReleaseDoubleArrayElements(env, data, raw, JNI_ABORT);
    if (status != 0) reject(env);
    return answer;
}
JNIEXPORT jdouble JNICALL Java_dev_rattleinterop_PSquare11_estimate(
    JNIEnv *env, jclass cls, jdoubleArray data, jdouble p) {
    (void)cls;
    return run(env, data, p, 0);
}
JNIEXPORT jdouble JNICALL Java_dev_rattleinterop_PSquare11_estimateOnce(
    JNIEnv *env, jclass cls, jdoubleArray data, jdouble p) {
    (void)cls;
    return run(env, data, p, 1);
}
