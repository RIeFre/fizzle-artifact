#!/bin/bash

cd /libafl-aflnet-bench
 
timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -D 1500000 -K -t 5000 --protocol MYSQL --input-dir=/in-mysql/ -W 50 -o /out --target-addr=tcp://127.0.0.1:3306 -- /home/main/experiments/server/build/sql/mariadbd --port=3306 --datadir=/home/main/experiments/server/data/ 

