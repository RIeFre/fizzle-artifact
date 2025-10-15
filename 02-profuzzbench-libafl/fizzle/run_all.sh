#!/bin/bash

#CPUID=0
CPUID=30

set -e

for TARGET in bftpd dcmtk dnsmasq exim kamailio lightftp live555 openssh openssl proftpd pureftpd tinydtls; do
    for i in $(seq 0 9); do
        docker run -dit --name="$TARGET-libafl-fizzle-0$i" --cpus=1 --cpuset-cpus="$CPUID" "$TARGET-libafl-fizzle" /bin/bash /run.sh
        sleep 5
        CPUID=$((CPUID + 1))
    done
done

