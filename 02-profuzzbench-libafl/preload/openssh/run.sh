#!/bin/bash

export AFL_NO_AFFINITY=1
export AFL_PRELOAD=/ld_preload_fuzz.so
export NYX_NET_PORT=22

# Run sshd and ssh once before fuzzing
rm -rf ~/.ssh
/home/ubuntu/experiments/openssh/install/sbin/sshd -d -e -p 22 -r -f /home/ubuntu/experiments/openssh/install/etc/sshd_config &
sleep 5
sshpass -p "ubuntu" ssh -oStrictHostKeyChecking=no ubuntu@127.0.0.1 -p 22 "exit"

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/home/ubuntu/experiments/in-ssh/' -o '/out/' -t 5000 --protocol SSH -- /home/ubuntu/experiments/openssh/sshd -d -e -p 22 -r -f /home/ubuntu/experiments/openssh/install/etc/sshd_config

