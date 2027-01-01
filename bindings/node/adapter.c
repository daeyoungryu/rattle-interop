// Synchronous UTF-16 bridge for edit distance. Node-API has a
// char16_t buffer API which preserves embedded NUL and lone surrogates.
#include <node_api.h>
#include <stdint.h>
#include <stdlib.h>
#include <uchar.h>
#include "text_core.h"
_Static_assert(sizeof(char16_t)==sizeof(uint16_t),"UTF-16 required");
static napi_value error(napi_env e,const char *m){
    napi_throw_error(e,NULL,m);return NULL;
}
static napi_value calc(napi_env e,napi_callback_info info){
    napi_value a[3],v;
    size_t n[2],argc=3;
    if(napi_get_cb_info(e,info,&argc,a,NULL,NULL)!=napi_ok||argc!=3)return error(e,"three arguments required");
    bool separate=false;
    if(napi_get_value_bool(e,a[2],&separate)!=napi_ok)return error(e,"boolean engine flag expected");
    for(int k=0;k<2;k++){
        if(napi_get_value_string_utf16(e,a[k],NULL,0,&n[k])!=napi_ok)return error(e,"string expected");
        if(n[k]>TC_MAX_UNITS)return error(e,"outside adapter limit");
    }
    char16_t *mem=malloc(sizeof(*mem)*(n[0]+n[1]+2));
    if(!mem)return error(e,"allocation failed");
    char16_t *s[]={mem,mem+n[0]+1};
    for(int k=0;k<2;k++){
        size_t written=0;
        if(napi_get_value_string_utf16(e,a[k],s[k],n[k]+1,&written)!=napi_ok||written!=n[k]){
            free(mem);return error(e,"invalid string conversion");
        }
    }
    int32_t result=tc_u16_v1(separate?TC_RATTLE_PROCESS:TC_EDIT,s[0],n[0],s[1],n[1]);
    free(mem);
    if(result<0||napi_create_int32(e,result,&v)!=napi_ok)return error(e,"engine rejected input or worker failed");
    return v;
}
static napi_value init(napi_env e,napi_value exports){
    napi_value fn;
    if(napi_create_function(e,"edit",NAPI_AUTO_LENGTH,calc,NULL,&fn)!=napi_ok||napi_set_named_property(e,exports,"edit",fn)!=napi_ok)return error(e,"init");
    return exports;
}
NAPI_MODULE(text_trial,init)
