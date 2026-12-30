// CPU affinity calls that Verilator's runtime references and emscripten's
// libc does not provide. The browser build runs on one thread, so they only
// have to exist.
#include <errno.h>
#include <pthread.h>
#include <sched.h>

extern "C" {

int pthread_getaffinity_np(pthread_t thread, size_t size, cpu_set_t* set) { return ENOSYS; }
int pthread_setaffinity_np(pthread_t thread, size_t size, const cpu_set_t* set) { return ENOSYS; }
int sched_getcpu(void) { return 0; }

} // extern "C"
