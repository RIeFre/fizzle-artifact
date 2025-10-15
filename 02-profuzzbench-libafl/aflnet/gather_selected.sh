#!/bin/bash

set -e

mkdir -p ../out-aflnet/
for TARGET in $@; do
    echo gathering $TARGET...
    docker cp $TARGET-libafl-aflnet:/out ../out-aflnet/$TARGET
done

