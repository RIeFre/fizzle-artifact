#!/bin/bash

export AFL_DEFER_FORKSRV=1
export AFL_NO_AFFINITY=1
export AFL_PRELOAD=/fizzle/target/release/libfizzle.so 
export FIZZLE_SINGLEPROCESS=1

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/home/ubuntu/experiments/in-tls' -o '/out/' -t 5000 --protocol TLS -- /home/ubuntu/experiments/openssl/apps/openssl s_server -key /home/ubuntu/experiments/openssl/key.pem -cert /home/ubuntu/experiments/openssl/cert.pem -4 -naccept 2 -no_anti_replay -quiet

