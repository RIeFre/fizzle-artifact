#!/bin/bash

set -e

if [ $# -ne 2 ]
then
    echo "Usage: ./patch_timeout.sh <target> <new-timeout>"
    exit 1
fi

TARGET=$1
TIMEOUT=$2

sed -i "s/86400/$TIMEOUT/g" $TARGET/run.sh

