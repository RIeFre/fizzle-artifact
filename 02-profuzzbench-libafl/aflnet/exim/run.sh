#!/bin/bash

cd /libafl-aflnet-bench/

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -D 10000 -K -t 5000 --protocol SMTP -o /out --input-dir=/home/ubuntu/experiments/in-smtp/ --target-addr=tcp://127.0.0.1:25 -- exim -bd -d -oX 25 -oP /var/lock/exim.pid
