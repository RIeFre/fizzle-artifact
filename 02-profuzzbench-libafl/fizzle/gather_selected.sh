#!/bin/bash

set -e

mkdir -p ../out-fizzle

for TARGET in "$@"; do
    echo copying $TARGET $i
    docker cp $TARGET-libafl-fizzle:/out ../out-fizzle/$TARGET
done

