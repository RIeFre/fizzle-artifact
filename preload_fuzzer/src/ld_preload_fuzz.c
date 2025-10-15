#define _GNU_SOURCE

#include <assert.h>
#include <sys/mman.h>
#include <dlfcn.h>
#include <stdint.h>
#include <sys/types.h>
#include <unistd.h>
#include <string.h>
#include <sys/uio.h>
#include <errno.h>
#include <fcntl.h>
#include <stdlib.h>
#include <sys/wait.h>
#include <inttypes.h>
#include <sys/syscall.h>
#include <sys/resource.h>
#include <time.h>
#include <link.h>
#include <stdbool.h>

#include "misc/crash_handler.h"
#include "misc/harness_state.h"

//#define HYPERCALL_KAFL_RELEASE_DEBUG

#define likely(x)       __builtin_expect((x),1)
#define unlikely(x)     __builtin_expect((x),0)

__attribute__((weak)) extern void __afl_manual_init();

__attribute__((weak)) extern unsigned int __afl_final_loc;
unsigned int* __afl_final_loc_ptr = &__afl_final_loc;

__attribute__((weak)) extern uint32_t __afl_dictionary_len;
uint32_t* __afl_dictionary_len_ptr = &__afl_dictionary_len;

__attribute__((weak)) extern uint8_t* __afl_dictionary;
uint8_t** __afl_dictionary_ptr = &__afl_dictionary;

#define DATA_BUFFER_SIZE 8388608
static unsigned char data_buffer[DATA_BUFFER_SIZE];
static size_t available_data = 0;
static size_t next_data = 0;
static size_t pkt_idx = 0;
static size_t pktlen = 0;
bool input_received = false;

size_t input_buffer_size = 0;
bool fuzz_process = false;

/* dump nyx-net payload */
bool payload_mode = false;

int stdin_fd = 0;


#ifdef DEBUG_MODE
#define DEBUG(f_, ...) fprintf(stderr, (f_), ##__VA_ARGS__)
#else
#define DEBUG(f_, ...) 
#endif

//#ifdef NET_FUZZ
#include "netfuzz/syscalls.h"
//#endif

#define ASAN_EXIT_CODE 101

bool fuzzer_ready = false;

ssize_t (*fptr_read)(int fd, void *data, size_t size);
ssize_t (*fptr_getline)(char **lineptr, size_t *n, FILE *stream);


void* trace_buffer = NULL;

void create_tmp_snapshot_handler(void){
    /* todo */
}

#ifndef LEGACY_MODE
size_t min_size_t(size_t a, size_t b){
    return a<b ? a : b;
}

/* don't enable this option for super mario */
/* TODO: make this option opt-in */
#ifdef NET_FUZZ
//#define EARLY_EXIT_NODES 35
#endif

void hexdump(const void* data, size_t size) {
	char ascii[17];
	size_t i, j;
	ascii[16] = '\0';
	for (i = 0; i < size; ++i) {
		fprintf(stderr, "%02X ", ((unsigned char*)data)[i]);
		if (((unsigned char*)data)[i] >= ' ' && ((unsigned char*)data)[i] <= '~') {
			ascii[i % 16] = ((unsigned char*)data)[i];
		} else {
			ascii[i % 16] = '.';
		}
		if ((i+1) % 8 == 0 || i+1 == size) {
			fprintf(stderr, " ");
			if ((i+1) % 16 == 0) {
				fprintf(stderr, "|  %s \n", ascii);
			} else if (i+1 == size) {
				ascii[(i+1) % 16] = '\0';
				if ((i+1) % 16 <= 8) {
					fprintf(stderr, " ");
				}
				for (j = (i+1) % 16; j < 16; ++j) {
					fprintf(stderr, "   ");
				}
				fprintf(stderr, "|  %s \n", ascii);
			}
		}
	}
}
 
unsigned char* bin_to_strhex(const unsigned char *bin, unsigned int binsz)
{
  unsigned char     hex_str[]= "0123456789abcdef";
  unsigned int      i;
	
  unsigned char *result;
  if (!(result = (unsigned char *)malloc(binsz * 3 + 1)))
    return (NULL);

  result[binsz * 3] = 0;

  if (!binsz)
    return (NULL);

  for (i = 0; i < binsz; i++)
    {
      result[i * 3 + 0] = hex_str[(bin[i] >> 4) & 0x0F];
      result[i * 3 + 1] = hex_str[(bin[i]     ) & 0x0F];
      result[i * 3 + 2] = 0x20;
    }
  return result;
}

ssize_t call_vm(void *data, size_t max_size, bool return_pkt_size, bool disable_dump_mode) {
    if (!input_received) {
        if (getenv("__AFL_DEFER_FORKSRV")) {
            DEBUG("calling __afl_manual_init()\n");
            __afl_manual_init();
        }

        size_t total_read = 0;
        DEBUG("ready for input from fuzzer...\n");
        fflush(stderr);
        int read_ret = real_read(stdin_fd, data_buffer, DATA_BUFFER_SIZE);
        if (read_ret < 0) {
            DEBUG("read() -> %i (%s)\n", read_ret, strerror(errno));
            real_abort();
        } else if (read_ret < 4) {
            DEBUG("read() returned less than 4 bytes\n");
            real_abort();
        }
        total_read = read_ret;
        DEBUG("fuzzer received %lu bytes of input.\n", total_read);
        /*
        unsigned char *hex = bin_to_strhex((unsigned char *)data_buffer, total_read);
        DEBUG("input: %s\n", hex);
        free(hex);
        */
        
        available_data = 0;
        next_data = 0;
        available_data |= ((size_t) data_buffer[next_data]) << 24;
        available_data |= ((size_t) data_buffer[next_data+1]) << 16;
        available_data |= ((size_t) data_buffer[next_data+2]) << 8;
        available_data |= ((size_t) data_buffer[next_data+3]);
        DEBUG("read available_data of %lu\n", available_data);

        while (total_read < available_data) {
            read_ret = real_read(stdin_fd, data_buffer, DATA_BUFFER_SIZE - total_read);
            if (read_ret <= 0) {
                DEBUG("read() -> %i (%s)\n", read_ret, strerror(errno));
                real_abort();
            }
            total_read += read_ret;
        }

        // Discard the Packets<T> total length field:
        next_data += 4;

        input_received = true;
    }

    if (pktlen == 0 && available_data == 0){
        DEBUG("%s: out of data\n", __func__);
        return -1;
    }

    if (pktlen == 0) {
        assert(available_data >= 4);

	// Our supplied length fields are big-endian.
        pktlen = 0;
        pktlen |= ((size_t) data_buffer[next_data]) << 24;
        pktlen |= ((size_t) data_buffer[next_data+1]) << 16;
        pktlen |= ((size_t) data_buffer[next_data+2]) << 8;
        pktlen |= ((size_t) data_buffer[next_data+3]);
        DEBUG("read pktlen of %lu\n", pktlen);
        next_data += 4;
        available_data -= 4;
        pkt_idx = next_data;
    }

    size_t return_len = max_size < pktlen ? max_size : pktlen;
    memcpy(data, &data_buffer[pkt_idx], return_len);

    if (get_harness_state()->udp_mode) {
        // Discard the remaining portions of the packet
        pkt_idx += pktlen;
        next_data += pktlen;
        available_data -= pktlen;
        pktlen = 0;

    } else {
        pkt_idx += return_len;
        next_data += return_len;
        available_data -= return_len;
        pktlen -= return_len;
    }

    DEBUG("returning %lu bytes\n", return_len);
    return (ssize_t) return_len;
}

#ifndef NET_FUZZ
ssize_t read(int fd, void *data, size_t size) {

  if (fuzzer_ready) {
    if (fd == 0) {

        ssize_t return_value = call_vm(data, size, false, false);
        //fprintf(stderr, "%s: %lx\n", __func__, return_value);

        if(return_value == -1){
        return 0;
        }
        return return_value;
    }
  }
  return fptr_read(fd, data, size);
}

ssize_t getline(char **lineptr, size_t *n, FILE *stream){
  if(fileno(stream) == 0){
    *lineptr = malloc(128);
    //printf("%p\n", *lineptr);
    ssize_t size = call_vm(*lineptr, 126, false, false);
    assert(size <= 126);
    if(size == -1){
      return -1; /* EOF*/
    }
    (*lineptr)[size] = '\n';
    (*lineptr)[size+1] = 0;
    return size; /* zero is not EOF, instead return -1 */
  }
  return fptr_getline(lineptr, n, stream);
}
#endif
#endif

/* fuzz */

int _mlock(void* dst, size_t size) {
    return syscall(SYS_mlock, dst, size);
}

int _munlock(void* dst, size_t size) {
    return syscall(SYS_munlock, dst, size);
}

int _mlockall(int flags){
    return syscall(SYS_mlockall, flags);
}

pid_t _fork(void){
    return syscall(SYS_fork);
}

long int random(void){
    return 0;
}

int rand(void){
    return 0;
}

typedef struct address_range_s{
    char* name;
    bool found;
    uintptr_t start;
    uintptr_t end; 

    uintptr_t ip0_a;
    uintptr_t ip0_b;

    uintptr_t ip1_a;
    uintptr_t ip1_b;
} address_range_t;

static int callback(struct dl_phdr_info *info, size_t size, void *data){
    address_range_t* ar = (address_range_t*) data;
    if(ar){
        if(!!strstr(info->dlpi_name, ar->name)){
            char *type;
            int p_type, j;

            for (j = 0; j < info->dlpi_phnum; j++) {
                if(j == 0){
                    ar->start = (uintptr_t)(info->dlpi_addr + info->dlpi_phdr[j].p_vaddr);
                    continue;
                }

                if(j == info->dlpi_phnum-1){
                    ar->end = (uintptr_t)(info->dlpi_addr + info->dlpi_phdr[j].p_vaddr) + info->dlpi_phdr[j].p_memsz;
                    ar->found = true;
                    break;
                }
            }
        }
    }
    return 0;
}

void calc_address_range(address_range_t* ar){

    dl_iterate_phdr(callback, (void*)ar);

    if(ar->found){
        ar->ip0_a = 0x1000UL;
        ar->ip0_b = ar->start-1;

        ar->ip1_a = ar->end;
#if defined(__i386__)
        ar->ip1_b = 0xfffff000;
#elif defined(__x86_64__)
        ar->ip1_b = 0x7ffffffff000;
#endif
    }
}

/* 
    Enable this option to boost targets running in reload mode. 
    Breaks non-reload mode.

     ** Experimental stuff as always! **
*/
void fast_exit(void){
#ifdef HYPERCALL_KAFL_RELEASE_DEBUG
    fprintf(stderr, "HYPERCALL_KAFL_RELEASE in %s %d (%d)\n", __func__, __LINE__, fuzz_process);
#endif
    if(fuzz_process){
        real__exit(0);
    }
}

 void pthread_exit(void *retval){
     fprintf(stderr, "%s: sig:\n", __func__);
    while(1){}
 }

#ifdef NET_FUZZ
void exit(int status){
#ifdef HYPERCALL_KAFL_RELEASE_DEBUG
    fprintf(stderr, "HYPERCALL_KAFL_RELEASE in %s %d (%d)\n", __func__, __LINE__, fuzz_process);
#endif
    if(fuzz_process){
        real__exit(0);
    }

    /* remove the following **two** lines if target runs as daemon (detached from termianl) */
    void (*real_exit)(int) = dlsym(RTLD_NEXT,"exit");
    real_exit(status);
    while(1){}
}
#endif

int raise(int sig){
    fprintf(stderr, "%s: sig: %d\n", __func__, sig);
    while(1){}
    real__exit(0);
    return 0;
}

int kill(pid_t pid, int sig){
    fprintf(stderr, "%s: sig: %d [PID:%d]\n", __func__, sig, pid);
    while(1){}
}


#ifdef NET_FUZZ
void _exit(int status){
    if(fuzz_process){
    #ifdef HYPERCALL_KAFL_RELEASE_DEBUG
        fprintf(stderr, "HYPERCALL_KAFL_RELEASE in %s %d\n", __func__, __LINE__);
    #endif
        real__exit(status);
    }
    else{
        real__exit(status);
    }
    while(1){}
}
#endif

pid_t fork(void){
    //fprintf(stderr, "ATTEMPT TO FORK?!!!\n");
    static int first_fork = 1;
    // For forkserver's sake
    if (first_fork) {
        int pid = _fork();
        if (pid == 0) {
            first_fork = 0;
        }
        return pid;
    } else {
        return 0;
    }

#ifdef LEGACY_MODE
    real__exit(0);
#endif
    return _fork();
    while(1){
    }
}

int execve(const char *filename, char *const argv[],
                  char *const envp[]){

#ifdef LEGACY_MODE
    /* fix to support bash out-of-the-box */
    real__exit(0);
#endif

    fprintf(stderr, "ATTEMPT TO execve?!!!\n");
    while(1){

    }
}

int execl(const char *pathname, const char *arg, ...){
    fprintf(stderr, "ATTEMPT TO %s?!!!\n", __func__);
    while(1){
    }
}
       
int execlp(const char *file, const char *arg, ...){
    fprintf(stderr, "ATTEMPT TO %s?!!!\n", __func__);
    while(1){
    }
}

int execle(const char *pathname, const char *arg, ...){
    fprintf(stderr, "ATTEMPT TO %s?!!!\n", __func__);
    while(1){
    }    
}
     
#ifdef LEGACY_MODE
int execv(const char *pathname, char *const argv[]){
    //fprintf(stderr, "ATTEMPT TO %s?!!!\n", __func__);
    real__exit(0);
    while(1){
    }     
}
#endif
       
int execvp(const char *file, char *const argv[]){
    fprintf(stderr, "ATTEMPT TO %s?!!!\n", __func__);
    while(1){
    }    
}
       
int execvpe(const char *file, char *const argv[],
                       char *const envp[]){
    fprintf(stderr, "ATTEMPT TO %s?!!!\n", __func__);
    while(1){
    }    
}

int clearenv(void){
    fprintf(stderr, "ATTEMPT TO clearenv?!!!\n");
    return 0;
}

void nyx_init_start(void){

     /* this process is fuzzed -> set this global var to true such that 
      * all exit handlers are able to check it and raise an exit hypercall 
      */
    fuzz_process = true;
    /* reconfigure all crash handlers one more time */
    init_crash_handling();   

    static bool already_called = false;
    assert(!already_called);
    already_called = true;

    int fd, fd2 = 0;
    int pipefd[2];
    int ret = pipe(pipefd);


    struct iovec iov;
    int pid;
    int status=0;
    int res = 0;
    int i;

    config_handler();

    if(get_harness_state()->fast_exit_mode){
        atexit(fast_exit);
    }

#ifdef NET_FUZZ
    atexit(fast_exit);
#endif 

    //fprintf(stderr, "========================================================\n");

    while(1){

/* fixme */
#ifndef NET_FUZZ
        pid = _fork();
#else
        pid = 0;
#endif

        if (!pid) {

#ifndef NET_FUZZ
#ifdef LEGACY_MODE
            if(stdin_mode){
                ret = pipe(pipefd);
            }
            else{
                fd = open(output_filename, O_RDWR | O_CREAT | O_TRUNC, O_RDWR);
            }
#endif
            //mlockall(MCL_CURRENT); // | MCL_FUTURE);
#endif
            fuzzer_ready = true;

            return;
        }
        else if(pid > 0){
            waitpid(pid, &status, WUNTRACED);

            if(get_harness_state()->fast_exit_mode){
                fprintf(stderr, "Error: --fast_reload_mode is not supported in non-reload mode...\n");
                real_abort();
            }
            
            if(WIFSIGNALED(status) || WEXITSTATUS(status) == ASAN_EXIT_CODE){
                real_abort();
            } 

            #ifdef REDIRECT_STDERR_TO_HPRINTF
            fprintf(stderr, "------------STDERR-----------\n");
            while(read(pipe_stderr_hprintf[0], buf, HPRINTF_MAX_SIZE)){
                fprintf(stderr, "%s", buf);
            }
            fprintf(stderr, "-----------------------------\n");
            #endif 
            #ifdef REDIRECT_STDOUT_TO_HPRINTF
            fprintf(stderr, "------------STDDOUT-----------\n");
            while(read(pipe_stdout_hprintf[0], buf, HPRINTF_MAX_SIZE)){
                fprintf(stderr, "%s", buf);
            }
            fprintf(stderr, "-----------------------------\n");
            #endif 
         
            real__exit(0);
        }
        else {
            fprintf(stderr, "Error: fork() has failed...\n");
            real_abort();
        }
    }
}

char *getenv(const char *name){

    if(get_harness_state()->afl_mode && !strcmp(name, "__AFL_SHM_ID")){
        return "5134680";
    }
    return real_getenv(name);
}

void *shmat(int shmid, const void *shmaddr, int shmflg){
    if(get_harness_state()->afl_mode && shmid == 5134680){
        if(!get_harness_state()->net_fuzz_mode){
#ifndef LEGACY_MODE
            //nyx_init_start();
#endif
        }
        return trace_buffer;
    }

    void* (*_shmat)(int shmid, const void *shmaddr, int shmflg) = dlsym(RTLD_NEXT, "shmat"); 
    return _shmat(shmid, shmaddr, shmflg);
}

void nyx_init(void){
    nyx_init_start();
}

int (*original_main) (int,char **, char **) = NULL;

int __main(int argc, char** argv, char** envp){



#ifdef LEGACY_MODE
    nyx_init();
#endif
    return original_main(argc, argv, envp);
}

int __libc_start_main(int (*main) (int,char **,char **),
              int argc,char **ubp_av,
              void (*init) (void),
              void (*fini)(void),
              void (*rtld_fini)(void),
              void (*stack_end)) {

    int (*original__libc_start_main)(int (*main) (int,char **,char **),
        int argc,char **ubp_av,
        void (*init) (void),
        void (*fini)(void),
        void (*rtld_fini)(void),
        void (*stack_end));    

/*
#ifdef NET_FUZZ
    init_syscall_fptr();
#endif
*/
    fuzz_process = false;
    init_syscall_fptr();

    original__libc_start_main = dlsym(RTLD_NEXT,"__libc_start_main");

    /* Check if this is our target process we want to fuzz. 
     *       **Rewrite this code** 
     */
    if(strcmp(ubp_av[0], "./target_executable")){
        fprintf(stderr, "Warning: argv[0] = %s\n", ubp_av[0]);
        return original__libc_start_main(main,argc,ubp_av, init,fini,rtld_fini,stack_end);
    }

    fptr_read = dlsym(RTLD_NEXT, "read"); 
    fptr_getline = dlsym(RTLD_NEXT, "getline"); 

    set_harness_state();
    init_crash_handling();

    original_main = main;

    return original__libc_start_main(__main,argc,ubp_av, init,fini,rtld_fini,stack_end);
}
