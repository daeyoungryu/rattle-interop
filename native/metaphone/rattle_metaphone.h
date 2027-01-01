/* SPDX-License-Identifier: MIT */
#ifndef rattle_metaphone_INCLUDED
#define rattle_metaphone_INCLUDED
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct { uint8_t *data; size_t len; } rattle_metaphone_buffer;
uint32_t rattle_metaphone_abi_version(void);
/* Mode 0 takes a worker packet. Mode 1 takes a UTF-8 JSON request.
   Return 0 for success, 1 invalid, 2 unknown, 3 limit, 4 internal error.
   Pass a live immutable input (NULL only for zero length) and a fresh,
   writable, disjoint output. Free it once, with this same library.
   No NUL terminator is appended. Do not copy ownership of the output. */
int32_t rattle_metaphone_invoke(int32_t mode, const uint8_t *data, size_t length, rattle_metaphone_buffer *out);
void rattle_metaphone_free(rattle_metaphone_buffer *out);
#ifdef __cplusplus
}
#endif
#endif
