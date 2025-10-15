#!/bin/bash

export AFL_IGNORE_PROBLEMS=1
export KAMAILIO_MODULES="/home/ubuntu/experiments/kamailio/src/modules"
export KAMAILIO_RUNTIME_DIR="/home/ubuntu/experiments/kamailio/runtime_dir"

cd /libafl-aflnet-bench/

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -D 10000 -K -t 5000 --protocol SIP -o /out --input-dir=/home/ubuntu/experiments/in-sip/ --target-addr=udp://127.0.0.1:5060 -c /home/ubuntu/experiments/run_pjsip -- /home/ubuntu/experiments/kamailio/src/kamailio -f /home/ubuntu/experiments/kamailio-basic.cfg -L $KAMAILIO_MODULES -Y $KAMAILIO_RUNTIME_DIR -n 1 -D -E

