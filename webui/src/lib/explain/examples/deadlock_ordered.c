#include <pthread.h>

pthread_mutex_t spoon = PTHREAD_MUTEX_INITIALIZER;
pthread_mutex_t knife = PTHREAD_MUTEX_INITIALIZER;

void *ann(void *unused) {
    pthread_mutex_lock(&spoon);
    pthread_mutex_lock(&knife);
    pthread_mutex_unlock(&knife);
    pthread_mutex_unlock(&spoon);
    return NULL;
}

void *bob(void *unused) {
    pthread_mutex_lock(&spoon);
    pthread_mutex_lock(&knife);
    pthread_mutex_unlock(&knife);
    pthread_mutex_unlock(&spoon);
    return NULL;
}

int main(void) {
    pthread_t a, b;
    pthread_create(&a, NULL, ann, NULL);
    pthread_join(a, NULL);
    pthread_create(&b, NULL, bob, NULL);
    pthread_join(b, NULL);
}
