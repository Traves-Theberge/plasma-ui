// Exercise the ABI without depending on a GPU or a particular installed face.
#include "../../../linux/typeset/layout.c"
#include <assert.h>
#include <stdio.h>

static void exercise(const char *s, float scale) {
    size_t len=strlen(s);
    uint32_t m[6]={0}, actual[6]={0};
    uint8_t probe[1]={42};
    int status=plasma_typeset_render((const uint8_t *)s,len,190,20,scale,2,0xabcdef,m,6,probe,1);
    assert(status==GROW && probe[0]==42 && m[3]<=2 && m[4]<=len);
    assert(m[0]<=190*scale && m[2]<=m[1]);
    size_t size=(size_t)m[0]*m[1]*4;
    uint8_t *aligned=malloc(size+1), *offset=malloc(size+2);
    assert(aligned && offset);
    memset(aligned,0xa5,size+1);
    memset(offset,0xa6,size+2);
    for (int unaligned=0; unaligned<=1; unaligned++) {
        uint8_t *dst=unaligned?offset+1:aligned;
        assert(plasma_typeset_render((const uint8_t *)s,len,190,20,scale,2,0xabcdef,
                                    actual,6,dst,size-1)==GROW);
        assert(dst[0]==(unaligned?0xa6:0xa5));
        assert(plasma_typeset_render((const uint8_t *)s,len,190,20,scale,2,0xabcdef,
                                    actual,6,dst,size)==OK);
        assert(!memcmp(actual,m,sizeof m));
    }
    assert(aligned[size]==0xa5 && offset[0]==0xa6 && offset[size+1]==0xa6);
    assert(!memcmp(aligned,offset+1,size));
    size_t painted=0;
    for (size_t i=0; i<size; i+=4) {
        if (aligned[i+3]) painted++;
        else assert(!aligned[i] && !aligned[i+1] && !aligned[i+2]);
    }
    assert(painted>0);
    free(aligned);
    free(offset);
}

int main(void) {
    const char *samples[]={"Launch 🚀", "קיצורים · Shortcuts", "Café 🇵🇱 👩‍💻 👍🏽",
                           "Studio\r\nConsole\nOutput", "first line wraps before the full text ends. And again."};
    for (int i=0;i<5;i++) {
        for (int k=2;k<=4;k++) exercise(samples[i],k*.5f);
    }
    uint32_t out[6];
    assert(plasma_typeset_render((const uint8_t *)"\xff",1,100,20,1,1,0,out,6,NULL,0)==INVALID);
    assert(plasma_typeset_render((const uint8_t *)"a\0b",3,100,20,1,1,0,out,6,NULL,0)==INVALID);
    assert(plasma_typeset_render((const uint8_t *)"a",1,NAN,20,1,1,0,out,6,NULL,0)==INVALID);
    assert(plasma_typeset_render((const uint8_t *)"a",1,100,20,1,1,0,out,5,NULL,0)==INVALID);
    puts("Raster bounds, equal aligned and unaligned output, alpha and invalid input checks passed.");
}
