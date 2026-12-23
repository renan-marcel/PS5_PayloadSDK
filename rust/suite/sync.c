#include <errno.h>
#include <pthread.h>
#include <semaphore.h>
#include <stddef.h>

#include <stdbool.h>
#include <stdatomic.h>
#ifdef __linux__
#include <stdlib.h>
#endif

// This executable has a single suite run. Latch errors at the join boundary
// so a change in the text or language of a diagnostic cannot resume tests.
static atomic_bool join_failed;
bool suite_join_failed(void) { return atomic_load(&join_failed); }

int __real_pthread_join(pthread_t, void **);
int __wrap_pthread_join(pthread_t worker, void **out) {
    int rc = __real_pthread_join(worker, out);
#ifdef __linux__
    // Exercise the failure path only after the host worker has really exited.
    if (!rc && getenv("FAIL_JOIN")) rc = EINVAL;
#endif
    if (rc) atomic_store(&join_failed, true);
    return rc;
}

static void *post_one(void *arg) {
    return sem_post((sem_t *)arg) == 0 ? NULL : arg;
}

static int empty(sem_t *sem) {
    return sem_trywait(sem) == -1 && errno == EAGAIN;
}

int suite_sync(int step) {
    if (step == 32 || step == 33) {
        pthread_mutex_t lock;
        if (pthread_mutex_init(&lock, NULL)) return 1;
        int rc = pthread_mutex_lock(&lock);
        if (!rc) {
            if (step == 33 && pthread_mutex_trylock(&lock) != EBUSY) rc = 2;
            if (pthread_mutex_unlock(&lock)) rc = 2;
        }
        if (pthread_mutex_destroy(&lock)) return 5;
        return rc ? 2 : 0;
    }
    // Static storage remains valid even if joining the worker fails.
    static sem_t sem;
    if (sem_init(&sem, 0, step == 34 ? 2 : 0)) return 1;
    int rc = 0;
    if (step == 34) {
        if (sem_trywait(&sem) || sem_trywait(&sem) || !empty(&sem)) rc = 2;
    } else if (step == 35) {
        if (!empty(&sem) || sem_post(&sem) || sem_trywait(&sem) || !empty(&sem)) rc = 2;
    } else {
        pthread_t worker;
        void *result = NULL;
        if (pthread_create(&worker, NULL, post_one, &sem)) rc = 3;
        else if (pthread_join(worker, &result)) return 4;
        else if (result || sem_trywait(&sem) || !empty(&sem)) rc = 2;
    }
    return sem_destroy(&sem) ? 5 : rc;
}
