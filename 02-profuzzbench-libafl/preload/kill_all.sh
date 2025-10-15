#!/bin/bash

for TARGET in bftpd dcmtk dnsmasq exim kamailio lightftp live555 openssh openssl proftpd pureftpd tinydtls; do
    for i in $(seq 0 9); do
        docker kill $TARGET-libafl-preload-0$i
    done
done

