#!/bin/bash

export AFL_DEFER_FORKSRV=1
export AFL_NO_AFFINITY=1
export AFL_PRELOAD=/ld_preload_fuzz.so
export NYX_NET_PORT=4433

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/home/ubuntu/experiments/in-tls' -o '/out/' -t 5000 --protocol TLS -- /home/ubuntu/experiments/openssl/apps/openssl s_server -key /home/ubuntu/experiments/openssl/key.pem -cert /home/ubuntu/experiments/openssl/cert.pem -4 -naccept 1 -no_anti_replay -quiet

