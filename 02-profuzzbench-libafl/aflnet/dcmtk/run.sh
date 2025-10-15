#!/bin/bash

cd /libafl-aflnet-bench/

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -D 10000 -K -t 5000 --protocol DICOM  -i /home/ubuntu/experiments/in-dicom/ -o /out --target-addr=tcp://127.0.0.1:5158 -c /home/ubuntu/experiments/clean.sh -- /home/ubuntu/experiments/dcmtk/build/bin/dcmqrscp -c /home/ubuntu/experiments/dcmqrscp.cfg --single-process

