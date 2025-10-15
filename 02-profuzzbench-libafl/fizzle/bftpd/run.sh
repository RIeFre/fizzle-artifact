#!/bin/bash

export AFL_DEFER_FORKSRV=1
export AFL_NO_AFFINITY=1
export FIZZLE_SINGLEPROCESS=1
export AFL_PRELOAD=/fizzle/target/release/libfizzle.so 

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/home/ubuntu/experiments/in-ftp/' -o '/out/' -t 2000 --protocol FTP -- /home/ubuntu/experiments/bftpd/bftpd -D -c /home/ubuntu/experiments/basic.conf
