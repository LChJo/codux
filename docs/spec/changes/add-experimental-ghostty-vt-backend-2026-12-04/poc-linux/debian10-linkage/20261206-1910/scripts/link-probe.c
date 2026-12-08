#include <dlfcn.h>
#include <pthread.h>
#include <stdio.h>
#include <sys/mman.h>

static void *worker(void *arg) {
    (void)arg;
    return 0;
}

int main(void) {
    pthread_t tid;
    if (pthread_create(&tid, 0, worker, 0) != 0) return 1;
    pthread_join(tid, 0);
    void *h = dlopen(0, RTLD_NOW);
    if (!h) return 2;
    if (!dlsym(h, "malloc")) return 3;
    dlclose(h);
    printf("link-probe-ok\n");
    return 0;
}
