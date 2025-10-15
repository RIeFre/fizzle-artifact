#!/bin/bash

sed -i 's/# username: "unbound"/username: "ubuntu"/' /home/main/experiments/unbound/install/etc/unbound/unbound.conf
sed -i 's/# logfile: ""/logfile: ""/' /home/main/experiments/unbound/install/etc/unbound/unbound.conf
sed -i 's|# chroot: "/home/main/experiments/unbound/install/etc/unbound"|chroot: ""|' /home/main/experiments/unbound/install/etc/unbound/unbound.conf
sed -i 's/# num-threads: 1/num-threads: 8/g' /home/main/experiments/unbound/install/etc/unbound/unbound.conf

cd /libafl-aflnet-bench
timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -D 10000 -K -t 5000 --protocol DNS --input-dir=/in-dns -o /out --target-addr=tcp://127.0.0.1:53 -- /home/main/experiments/unbound/install/sbin/unbound -d
