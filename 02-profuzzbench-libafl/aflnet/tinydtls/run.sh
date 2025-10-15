#!/bin/bash

cd /libafl-aflnet-bench/

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/home/ubuntu/experiments/in-dtls/' -o '/out/' -t 5000 --protocol DTLS --target-addr=udp://127.0.0.1:20220 -D 10000 -K -W 30 -- /home/ubuntu/experiments/tinydtls/tests/dtls-server

