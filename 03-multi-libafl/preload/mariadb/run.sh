#!/bin/bash

export AFL_PRELOAD=/ld_preload_fuzz.so
export NYX_NET_PORT=3306

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/in-mysql/' -o '/out/' -t 5000 --protocol MYSQL -- /home/main/experiments/server/build/sql/mariadbd --port=3306 --datadir=/home/main/experiments/server/data/

