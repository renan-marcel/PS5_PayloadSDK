// Local doubles only. No network, audio device or console is accessed.
#include <assert.h>
#include <dirent.h>
#include <errno.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <ps5platform/microphone.h>

static int resources, users;
static bool fail(void) { return getenv("SAMPLE_FAIL") != NULL; }
__attribute__((destructor)) static void balanced(void) {
    assert(resources == 0 && users == 0);
}

int sceKernelSendNotificationRequest(int a, unsigned char *req, size_t n, int b) {
    assert(!a && !b && n == 3120 && req[n-1] == 0);
    puts((char *)req + 45);
    return fail() ? -1 : 0;
}
int sceNotificationSend(int user, bool logged, const char *json) {
    assert(user == 254 && logged);
    puts(json);
    return 0;
}
int sceUserServiceInitialize(void *p) { assert(!p); users++; return 0; }
int sceUserServiceTerminate(void) { users--; return 0; }
int sceSystemServiceLaunchWebBrowser(const char *url, void *p) {
    assert(users && !p); puts(url); return 0;
}
int sceUserServiceGetInitialUser(int *id) { return -1; }
int sceUserServiceGetForegroundUser(int *id) { return -1; }
int sceUserServiceGetLoginUserIdList(int *ids) { ids[1]=42; return 0; }
static ps5_microphone_stats_t stats;
int ps5_microphone_open(ps5_microphone_t **p,const ps5_microphone_options_t *opt) {
    assert(opt->user_id==42 && opt->frames_per_read==256 && opt->queue_frames==4096);
    stats.sample_rate=16000;
    *p=(void *)&stats;
    resources++;
    return 0;
}
void ps5_microphone_get_stats(ps5_microphone_t *p,ps5_microphone_stats_t *out){*out=stats;}
int ps5_microphone_read(ps5_microphone_t *p,int16_t *out,size_t n,unsigned timeout) {
    assert(n==256 && timeout==1000);
    if(fail()) return -1;
    for(size_t i=0;i<n;i++) out[i]=INT16_MIN;
    stats.captured_frames+=n;
    stats.delivered_frames+=n;
    return (int)n;
}
void ps5_microphone_close(ps5_microphone_t *p){resources--;}

int sceNetInit(void){return 0;}
int sceNetPoolCreate(const char *name,int size,int flags){return ++resources;}
int sceSslInit(size_t size){return ++resources;}
int sceHttp2Init(int pool,int ssl,size_t size,int n){return ++resources;}
int sceHttp2CreateTemplate(int http,const char *agent,int version,int proxy){
    return fail() ? -7 : ++resources;
}
int sceHttp2CreateRequestWithURL(int t,const char *method,const char *url,uint64_t len){
    assert(!strcmp(method,"GET") && !strcmp(url,"https://example.org/"));
    return ++resources;
}
int sceHttp2SendRequest(int id,const void *buf,size_t size){return 0;}
int sceHttp2GetStatusCode(int id,int *status){*status=200; return 0;}
int sceHttp2ReadData(int id,void *out,size_t n){
    static int calls;
    assert(n>=2);
    if(calls++ == 2) return 0;
    memcpy(out,"OK",2);
    return 2;
}
#define RELEASE(fn) int fn(int id){assert(id==resources); resources--; return 0;}
RELEASE(sceNetPoolDestroy)
RELEASE(sceSslTerm)
RELEASE(sceHttp2Term)
RELEASE(sceHttp2DeleteTemplate)
RELEASE(sceHttp2DeleteRequest)

int sceKernelGetHwModelName(char *p){strcpy(p,"mock"); return 0;}
int sceKernelGetHwSerialNumber(char *p){assert(getenv("ALLOW_SERIAL")); strcpy(p,"test-id"); return 0;}
int64_t sceKernelGetCpuFrequency(void){return 3000000000LL;}
int sceKernelGetCpuTemperature(int *p){*p=45; return 0;}
int sceKernelGetSocSensorTemperature(int index,int *p){*p=44; return 0;}
int mounts(const void **table){*table=&stats; return 1;}
uint64_t mount_fields(const void *table,int i,const char **from,const char **to,const char **kind){
    assert(i==0); *from="disk"; *to="/mock"; *kind="ufs"; return 1;
}
void *ps5_opendir(const char *p){return opendir(p);}
int ps5_closedir(void *p){return closedir(p);}
int next_name(void *dir,const char **name){
    errno=0;
    struct dirent *entry=readdir(dir);
    if(!entry) return errno ? -1 : 0;
    *name=entry->d_name; return 1;
}
int path_kind(const char *path){
    struct stat st;
    if(lstat(path,&st)) return -1;
    return S_ISDIR(st.st_mode);
}
int __real_mkstemp(char *);
int __wrap_mkstemp(char *path) {
    // Redirect the SDK's template into the test's temporary directory.
    strcpy(path,"./temp-XXXXXX");
    return __real_mkstemp(path);
}
