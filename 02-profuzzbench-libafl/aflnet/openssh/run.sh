#!/bin/bash

rm -rf ~/.ssh
/home/ubuntu/experiments/openssh/sshd -d -e -p 22 -r -f /home/ubuntu/experiments/openssh/sshd_config &
sleep 5
sshpass -p "ubuntu" ssh -oStrictHostKeyChecking=no ubuntu@127.0.0.1 -p 22 "exit"

cd /libafl-aflnet-bench/

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -D 10000 -K -t 5000 --protocol SSH -o /out --input-dir=/home/ubuntu/experiments/in-ssh/ --target-addr=tcp://127.0.0.1:22 -- /home/ubuntu/experiments/openssh/sshd -d -e -p 22 -r -f /home/ubuntu/experiments/openssh/sshd_config

