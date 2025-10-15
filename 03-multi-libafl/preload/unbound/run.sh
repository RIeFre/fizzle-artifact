#!/bin/bash

export AFL_PRELOAD=/ld_preload_fuzz.so
export NYX_NET_PORT=53
export NYX_UDP_MODE=1

sed -i 's/# username: "unbound"/username: "ubuntu"/' /home/main/experiments/unbound/install/etc/unbound/unbound.conf
sed -i 's/# logfile: ""/logfile: ""/' /home/main/experiments/unbound/install/etc/unbound/unbound.conf
sed -i 's|# chroot: "/home/main/experiments/unbound/install/etc/unbound"|chroot: ""|' /home/main/experiments/unbound/install/etc/unbound/unbound.conf
sed -i 's/# num-threads: 1/num-threads: 8/g' /home/main/experiments/unbound/install/etc/unbound/unbound.conf

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/in-dns/' -o '/out/' -t 5000 --protocol DNS -- /home/main/experiments/unbound/install/sbin/unbound -d

