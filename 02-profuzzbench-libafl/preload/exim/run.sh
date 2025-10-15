#!/bin/bash

export AFL_NO_AFFINITY=1
export AFL_PRELOAD=/ld_preload_fuzz.so
export NYX_NET_PORT=25
# export NYX_WAIT_SEND=1

cd /libafl-fizzle-bench

# For some inexplicable reason (NOT related to the /out directory), the first run of exim will ALWAYS hang, and the second run will ALWAYS run successfully.
# Temporary fix since we're running up against the paper deadline... and I've already spent upwards of 250 hours getting Nyx-Net code to work :P.
cargo run --release -- -i '/home/ubuntu/experiments/in-smtp/' -o '/out/' -t 5000 --protocol SMTP -- exim -bd -d -oX 25 -oP /var/lock/exim.pid &
CMD_PID=$!

sleep 6
kill $CMD_PID
sleep 3

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/home/ubuntu/experiments/in-smtp/' -o '/out/' -t 5000 --protocol SMTP -- exim -bd -d -oX 25 -oP /var/lock/exim.pid

