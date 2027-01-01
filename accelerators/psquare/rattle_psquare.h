// SPDX-License-Identifier: MIT
#ifndef RATTLE_PSQUARE_H
#define RATTLE_PSQUARE_H
#include <stdint.h>
#include <stddef.h>
#ifdef __cplusplus
extern "C" {
#endif
/* A fresh stream, percentile in 0..100. The input must contain n readable
 * doubles, aligned and separate from the writable double out. For n=0, data
 * may be NULL. Status 0 means success, 1 means invalid values and 2 means
 * invalid buffer framing. On failure out is unchanged. */
int32_t rattle_psquare_v11(const double *data, size_t n, double percentile, double *out);
/* Same contract, with updates starting at sample six (revision 8424770). */
int32_t rattle_psquare_once(const double *data, size_t n, double percentile, double *out);
#ifdef __cplusplus
}
#endif
#endif
