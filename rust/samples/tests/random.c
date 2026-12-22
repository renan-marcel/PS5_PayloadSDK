#include <string.h>
int sceRandomGetRandomNumber(unsigned char *out,size_t n){
    memset(out,0xab,n);
    return 0;
}
