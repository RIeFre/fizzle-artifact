#!/bin/bash

export AFL_DEFER_FORKSRV=1
export AFL_NO_AFFINITY=1
export AFL_PRELOAD=/fizzle/target/release/libfizzle.so 
export FIZZLE_SINGLEPROCESS=1 

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/home/ubuntu/experiments/in-sip/' -o '/out/' -t 5000 --protocol SIP -- /home/ubuntu/experiments/kamailio/src/kamailio -f /home/ubuntu/experiments/kamailio-basic.cfg -L /home/ubuntu/experiments/kamailio/src/modules -Y /home/ubuntu/experiments/runtime_dir

