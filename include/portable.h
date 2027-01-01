#ifndef RATTLE_PORTABLE_ABI_V1_H
#define RATTLE_PORTABLE_ABI_V1_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
/* Version 1. Synchronous, caller-owned inputs, no retained pointers.
   Pass valid, aligned, immutable arrays, or NULL only if the length is zero.
   Non-negative result on success, -1 on invalid input, -2 on caught panic.
   Lengths are in elements for DTW and in bytes for UTF-8 and ASCII. */
uint32_t rp_abi_version(void);
int64_t rp_dtw(const uint32_t *a, size_t an, const uint32_t *b, size_t bn);
int64_t rp_edit_utf8(const uint8_t *a, size_t an, const uint8_t *b, size_t bn);
int64_t rp_luhn(const uint8_t *s, size_t n);
int64_t rp_tile_id(uint32_t z, uint32_t x, uint32_t y);
/* Batch output is written on success only. cap is the number of writable
   output elements. All input and output buffers must be disjoint.
   Returns count or a negative status. Triples are z,x,y in that order. */
int64_t rp_tiles_batch(const uint32_t *xyz, size_t count, uint64_t *out, size_t cap);
int64_t rp_luhn_fixed(const uint8_t *data, size_t count, size_t width, uint8_t *out, size_t cap);
#ifdef __cplusplus
}
#endif
#endif
