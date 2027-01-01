#ifndef TEXT_CORE_BRIDGE_V1
#define TEXT_CORE_BRIDGE_V1
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
enum { TC_EDIT=0, TC_LCS=1, TC_LCS_DISTANCE=2, TC_RATTLE_PROCESS=16,
       TC_MAX_UNITS=8192, TC_INVALID=-1, TC_LIMIT=-2, TC_INTERNAL=-3, TC_WORKER_ERROR=-4 };
/* Returns a nonnegative score or a negative status. Lengths count elements.
 * Buffers must be readable, aligned and immutable until return.
 * A NULL pointer is allowed only with zero length. No ownership transfer.
 * Use TC_RATTLE_PROCESS only with a trusted, fixed TC_RATTLE executable. */
int32_t tc_bytes_v1(uint32_t op,const uint8_t *a,size_t n,const uint8_t *b,size_t m);
int32_t tc_u16_v1(uint32_t op,const uint16_t *a,size_t n,const uint16_t *b,size_t m);
#ifdef __cplusplus
}
#endif
#endif
