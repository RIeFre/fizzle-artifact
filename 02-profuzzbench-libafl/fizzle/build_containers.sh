#!/bin/bash

set -e

for TARGET in bftpd dcmtk dnsmasq exim kamailio lightftp live555 openssh openssl proftpd pureftpd tinydtls; do
    docker build -f ./$TARGET/Dockerfile -t $TARGET-libafl-fizzle ../../
done

