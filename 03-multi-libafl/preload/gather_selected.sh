#!/bin/bash

set -e

mkdir ../out-preload/

for TARGET in $@; do
    echo "copying $TARGET..."
    docker cp $TARGET-libafl-preload:/out ../out-preload/$TARGET
done

