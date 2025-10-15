#!/bin/bash

export AFL_IGNORE_PROBLEMS=1
export AFL_NO_AFFINITY=1
export AFL_PRELOAD=/ld_preload_fuzz.so
export NYX_NET_PORT=5060
export NYX_UDP_MODE=1

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/home/ubuntu/experiments/in-sip/' -o '/out/' -t 5000 --protocol SIP -- /home/ubuntu/experiments/kamailio/src/kamailio -f /home/ubuntu/experiments/kamailio-basic.cfg -L /home/ubuntu/experiments/kamailio/src/modules -Y /home/ubuntu/experiments/runtime_dir

