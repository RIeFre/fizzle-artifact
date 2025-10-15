#!/bin/bash

export AFL_PERSISTENT=1
export AFL_DEFER_FORKSRV=1
export FIZZLE_SINGLEPROCESS=1
export AFL_PRELOAD=/fizzle/target/release/libfizzle.so
export FIZZLE_UID=1000
export FIZZLE_PERSISTENT_LOOP=700

sed -i 's/# username: "unbound"/username: "ubuntu"/' /home/main/experiments/unbound/install/etc/unbound/unbound.conf
sed -i 's/# logfile: ""/logfile: ""/' /home/main/experiments/unbound/install/etc/unbound/unbound.conf
sed -i 's|# chroot: "/home/main/experiments/unbound/install/etc/unbound"|chroot: ""|' /home/main/experiments/unbound/install/etc/unbound/unbound.conf
sed -i 's/# num-threads: 1/num-threads: 8/g' /home/main/experiments/unbound/install/etc/unbound/unbound.conf

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/in-dns/' -o '/out/' -t 5000 --protocol DNS -- /home/main/experiments/unbound/install/sbin/unbound -d

