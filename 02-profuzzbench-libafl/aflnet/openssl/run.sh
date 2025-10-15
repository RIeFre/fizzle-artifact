#!/bin/bash

cd /libafl-aflnet-bench/

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/home/ubuntu/experiments/in-tls' -o '/out/' -t 5000 --protocol TLS -D 10000 -K -W 100 --target-addr tcp://127.0.0.1:4433 -- /home/ubuntu/experiments/openssl/apps/openssl s_server -key /home/ubuntu/experiments/openssl/key.pem -cert /home/ubuntu/experiments/openssl/cert.pem -4 -naccept 1 -no_anti_replay -quiet
