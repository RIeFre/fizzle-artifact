#!/bin/bash

export AFL_DEFER_FORKSRV=1
export AFL_NO_AFFINITY=1
export AFL_PRELOAD=/fizzle/target/release/libfizzle.so 
export FIZZLE_SINGLEPROCESS=1

cd /libafl-fizzle-bench


timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/home/ubuntu/experiments/in-ftp' -o '/out/' -t 5000 --protocol FTP -- /home/ubuntu/experiments/LightFTP/Source/Release/fftp /home/ubuntu/experiments/LightFTP/Source/Release/fftp.conf 2200
