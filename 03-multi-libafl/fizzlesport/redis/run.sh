#!/bin/bash

export AFL_PERSISTENT=1
export AFL_DEFER_FORKSRV=1
export FIZZLE_SINGLEPROCESS=1
export AFL_PRELOAD=/fizzle/target/release/libfizzle.so
export FIZZLE_UID=1000
export FIZZLE_PERSISTENT_LOOP=50

export FIZZLE_TIMEOUT=10

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/in-redis/' -o '/out/' -t 5000 --protocol REDIS -- /home/main/redis/src/redis-server

