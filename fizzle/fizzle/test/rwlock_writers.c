// A writer that waited for another writer must own the lock when it wakes up.
// Fizzle woke it without the lock: wrlock() returned ETIMEDOUT and the unlock
// panicked. Self-checking: exits 0 natively and under libfizzle.so.
#include <assert.h>
#include <pthread.h>
#include <unistd.h>

static pthread_rwlock_t lock;
static int turns;

static void *writer(void *arg) {
    (void)arg;
    assert(pthread_rwlock_wrlock(&lock) == 0);
    turns++;
    assert(pthread_rwlock_unlock(&lock) == 0);
    return NULL;
}

int main() {
    pthread_t t[2];
    assert(pthread_rwlock_init(&lock, NULL) == 0);
    assert(pthread_rwlock_wrlock(&lock) == 0);
    for (int i = 0; i < 2; i++) assert(pthread_create(&t[i], NULL, writer, NULL) == 0);
    usleep(100000); // both writers wait now
    assert(turns == 0);
    assert(pthread_rwlock_unlock(&lock) == 0);
    for (int i = 0; i < 2; i++) assert(pthread_join(t[i], NULL) == 0);
    assert(turns == 2);
    assert(pthread_rwlock_wrlock(&lock) == 0);
    assert(pthread_rwlock_unlock(&lock) == 0);
    return 0;
}
