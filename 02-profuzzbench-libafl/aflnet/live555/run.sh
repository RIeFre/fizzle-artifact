#!/bin/bash

cd /home/ubuntu/experiments/live555/testProgs

timeout -k 0 --preserve-status $FUZZ_TIMEOUT /libafl-aflnet-bench/target/release/libafl-aflnet-bench -D 10000 -K -t 5000 --protocol RTSP -o /out --input-dir=/home/ubuntu/experiments/in-rtsp/ --target-addr=tcp://127.0.0.1:8554 -- /home/ubuntu/experiments/live555/testProgs/testOnDemandRTSPServer 8554
