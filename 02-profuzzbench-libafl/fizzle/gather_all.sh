#!/bin/bash

for TARGET in bftpd dcmtk dnsmasq exim kamailio lightftp live555 openssh openssl proftpd pureftpd tinydtls; do
    for i in $(seq 0 9); do
        echo copying $TARGET $i
        docker cp $TARGET-libafl-fizzle-0$i:/out ../out-fizzle-profuzzbench/$TARGET-libafl-fizzle-$i
    done
done

