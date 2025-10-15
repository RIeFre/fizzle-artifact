#!/bin/bash

#for TARGET in bftpd dcmtk dnsmasq exim kamailio lightftp live555 openssh openssl proftpd pureftpd tinydtls; do
for TARGET in live555; do
    for i in $(seq 0 9); do
        echo gathering $TARGET $i...
        docker cp $TARGET-libafl-aflnet-0$i:/out ../out-aflnet-profuzzbench/$TARGET-libafl-aflnet-$i
    done
done

