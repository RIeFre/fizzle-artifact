#!/bin/bash

set -e

mkdir ../out-aflnet/

for TARGET in $@; do
    echo "copying $TARGET..."
    docker cp $TARGET-libafl-aflnet:/out ../out-aflnet/$TARGET
done

