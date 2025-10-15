#!/bin/bash

export AFL_DEFER_FORKSRV=1
export AFL_NO_AFFINITY=1
export AFL_PRELOAD=/fizzle/target/release/libfizzle.so 
export FIZZLE_SINGLEPROCESS=1
export FIZZLE_TIMEOUT=2 # 2ms timeout

cd /home/ubuntu/experiments/live555/testProgs

# TODO: need to fix timeout
timeout -k 0 --preserve-status $FUZZ_TIMEOUT /libafl-fizzle-bench/target/release/libafl-fizzle-bench -i '/home/ubuntu/experiments/in-rtsp' -o '/out/' -t 400 --protocol RTSP -- /home/ubuntu/experiments/live555/testProgs/testOnDemandRTSPServer 8554
