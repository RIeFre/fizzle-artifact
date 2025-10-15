#!/bin/bash

cd /libafl-aflnet-bench/

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/home/ubuntu/experiments/in-ftp' -o '/out/' -t 5000 --protocol FTP --target-addr=tcp://127.0.0.1:2200 -c /home/ubuntu/experiments/ftpclean -- /home/ubuntu/experiments/LightFTP/Source/Release/fftp /home/ubuntu/experiments/LightFTP/Source/Release/fftp.conf 2200
