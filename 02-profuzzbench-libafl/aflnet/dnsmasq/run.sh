#!/bin/bash

cd /libafl-aflnet-bench/

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -D 10000 -K -t 5000 --protocol DNS -o /out --input-dir=/home/ubuntu/experiments/in-dns/ --target-addr=udp://127.0.0.1:5353 -- /home/ubuntu/experiments/dnsmasq/src/dnsmasq
