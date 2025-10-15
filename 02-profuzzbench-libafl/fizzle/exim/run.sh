#!/bin/bash

export AFL_DEFER_FORKSRV=1
export AFL_NO_AFFINITY=1
export AFL_PRELOAD=/fizzle/target/release/libfizzle.so 
export FIZZLE_UID=0
export FIZZLE_CLEANUP_CHILDREN=1
#export AFL_DEBUG=1
#export RUST_LOG=trace

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/home/ubuntu/experiments/in-smtp/' -o '/out/' -t 800 --protocol SMTP -- exim -bd -d -oX 25 -oP /var/lock/exim.pid

