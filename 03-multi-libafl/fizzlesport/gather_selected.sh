#!/bin/bash

set -e

mkdir ../out-fizzlesport/

for TARGET in $@; do
    echo "copying $TARGET..."
    docker cp $TARGET-libafl-fizzlesport:/out ../out-fizzlesport/$TARGET
done

