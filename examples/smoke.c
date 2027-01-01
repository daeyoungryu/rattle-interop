#include "text_core.h"
#include <stdio.h>
int main(int argc,char **argv) {
    (void)argv;
    const uint8_t a[]="kitten", b[]="sitting";
    for (int engine=0; engine < (argc>1 ? 2 : 1); engine++) {
        int d=tc_bytes_v1(TC_EDIT | (engine ? TC_RATTLE_PROCESS : 0),a,6,b,7);
        if (d!=3) return 1;
        printf("%s edit=%d\n",engine ? "Rattle" : "Rust",d);
    }
    return 0;
}
