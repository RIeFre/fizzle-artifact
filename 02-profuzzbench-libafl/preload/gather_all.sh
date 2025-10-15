#!/bin/bash

#for TARGET in bftpd dcmtk dnsmasq exim kamailio lightftp live555 openssh openssl proftpd pureftpd tinydtls; do
for TARGET in exim; do
    for i in $(seq 0 9); do
        echo gathering $TARGET $i...
        docker cp $TARGET-libafl-preload-0$i:/out ../out-preload-profuzzbench/$TARGET-libafl-preload-$i
    done
done

