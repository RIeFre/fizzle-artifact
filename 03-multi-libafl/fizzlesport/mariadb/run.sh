#!/bin/bash

export AFL_PERSISTENT=1
export AFL_DEFER_FORKSRV=1
export FIZZLE_SINGLEPROCESS=1
export AFL_PRELOAD=/fizzle/target/release/libfizzle.so
export FIZZLE_UID=1000
export FIZZLE_TICK=10000000
export FIZZLE_PERSISTENT_LOOP=200

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/in-mysql/' -o '/out/' -t 5000 --protocol MYSQL -- /home/main/experiments/server/build/sql/mariadbd --port=3306 --datadir=/home/main/experiments/server/data/

