#!/bin/bash

export AFL_NO_AFFINITY=1
export AFL_PRELOAD=/ld_preload_fuzz.so
export NYX_NET_PORT=8554

cd /home/ubuntu/experiments/live555/testProgs

timeout -k 0 --preserve-status $FUZZ_TIMEOUT /libafl-fizzle-bench/target/release/libafl-fizzle-bench -i '/home/ubuntu/experiments/in-rtsp' -o '/out/' -t 5000 --protocol RTSP -- /home/ubuntu/experiments/live555/testProgs/testOnDemandRTSPServer 8554
