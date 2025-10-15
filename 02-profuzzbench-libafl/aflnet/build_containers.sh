#!/bin/bash

# Script for building each of the aflnet-profuzzbench targets.
# This must be called from its directory it resides in.

set -e

for TARGET in bftpd dcmtk dnsmasq exim kamailio lightftp live555 openssh openssl proftpd pureftpd tinydtls; do
    docker build -f ./$TARGET/Dockerfile -t $TARGET-libafl-aflnet ../../
done

