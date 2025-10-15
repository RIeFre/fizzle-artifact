#!/bin/bash

export AFL_DEFER_FORKSRV=1
export AFL_NO_AFFINITY=1
export AFL_PRELOAD=/fizzle/target/release/libfizzle.so 
export FIZZLE_SINGLEPROCESS=1

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/home/ubuntu/experiments/in-dicom' -o '/out/' -t 2000 --protocol DICOM -- /home/ubuntu/experiments/dcmtk/build/bin/dcmqrscp --single-process -c /home/ubuntu/experiments/dcmqrscp.cfg
