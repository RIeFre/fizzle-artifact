#!/bin/bash

export AFL_DEFER_FORKSRV=1
export AFL_NO_AFFINITY=1
export FIZZLE_TIMEOUT=3100000 # 3.1 seconds
export FIZZLE_SINGLEPROCESS=1
export AFL_PRELOAD=/fizzle/target/release/libfizzle.so 

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/home/ubuntu/experiments/in-ftp/' -o '/out/' -t 5000 --protocol FTP -- /home/ubuntu/experiments/pure-ftpd/src/pure-ftpd -A
