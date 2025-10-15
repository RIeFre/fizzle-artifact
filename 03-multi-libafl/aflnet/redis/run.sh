#!/bin/bash

cd /libafl-aflnet-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -D 10000 -K -t 5000 --protocol REDIS --input-dir=/in-redis/ -o /out --target-addr=tcp://127.0.0.1:6379 -- /home/main/redis/src/redis-server
