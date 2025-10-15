#!/bin/bash

cd /libafl-aflnet-bench/

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -o /out -D 10000 -K -t 5000 --protocol FTP --input-dir=/home/ubuntu/experiments/in-ftp/ --target-addr=tcp://127.0.0.1:21 -c /home/ubuntu/experiments/clean -- /home/ubuntu/experiments/proftpd/proftpd -n -c /home/ubuntu/experiments/basic.conf -X
