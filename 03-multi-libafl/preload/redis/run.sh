#!/bin/bash

export AFL_PRELOAD=/ld_preload_fuzz.so
export NYX_NET_PORT=6379

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/in-redis/' -o '/out/' -t 5000 --protocol REDIS -- /home/main/redis/src/redis-server

