#!/bin/bash

cd /libafl-aflnet-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -W 30 -D 10000 -K -t 5000 --protocol FTP --input-dir=/in-ftp/ -o /out -c /clean.sh --target-addr=tcp://127.0.0.1:21 -- /home/main/experiments/filezilla-server/install/bin/filezilla-server

