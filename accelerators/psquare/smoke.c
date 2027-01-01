#include "rattle_psquare.h"
#include <assert.h>
#include <math.h>
#include <stdio.h>
int main(void) {
    const double x[] = {2,9,3,7,6,7,8,9,11,10,14};
    double y = 0.0;
    assert(!rattle_psquare_v11(x,11,50,&y) && y == 7.6875);
    assert(rattle_psquare_v11(NULL,1,50,&y)==2 && y == 7.6875);
    assert(rattle_psquare_v11(x,11,50,NULL)==2);
    assert(rattle_psquare_v11(x,11,NAN,&y)==1 && y == 7.6875);
    assert(!rattle_psquare_v11(NULL,0,50,&y) && isnan(y));
    assert(!rattle_psquare_once(x,11,50,&y) && y == 8.577835648148149);
    assert(rattle_psquare_once(NULL,1,50,&y)==2 && y == 8.577835648148149);
    puts("C ABI passed");
    return 0;
}
