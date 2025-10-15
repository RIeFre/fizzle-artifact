#!/bin/bash

cd /libafl-aflnet-bench/

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -D 10000 -K -t 5000 -W 30 -w 30 --protocol FTP -i /home/ubuntu/experiments/in-ftp/ -o /out --target-addr=tcp://127.0.0.1:21 -c /home/ubuntu/experiments/clean -- /home/ubuntu/experiments/pure-ftpd/src/pure-ftpd -A
