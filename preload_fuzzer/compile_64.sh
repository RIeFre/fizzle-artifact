mkdir -p target

MODE="${CLIENT_MODE}"

# Add  -DDEBUG_MODE for debugging
clang-17 -shared -g -O0 -m64 -Werror -DNO_PT_NYX $EXTRA $MODE -fPIC src/ld_preload_fuzz.c src/misc/crash_handler.c src/misc/harness_state.c src/netfuzz/inject.c src/netfuzz/syscalls.c src/netfuzz/socket_cache.c -DNET_FUZZ -o target/ld_preload_fuzz.so -ldl -Isrc
