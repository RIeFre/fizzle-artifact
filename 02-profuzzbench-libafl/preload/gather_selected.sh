#!/bin/bash

set -e

mkdir -p ../out-preload

for TARGET in $@; do
    echo gathering $TARGET...
    docker cp $TARGET-libafl-preload:/out ../out-preload/$TARGET
done

