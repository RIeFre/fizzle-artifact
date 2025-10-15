#!/bin/bash

CPUID=4

set -e

FUZZ_TIMEOUT=$1
shift

for TARGET in $@; do
    docker run -dit --env FUZZ_TIMEOUT=$FUZZ_TIMEOUT --name="$TARGET-libafl-fizzlesport" --cpus=1 --cpuset-cpus="$CPUID" "$TARGET-libafl-fizzlesport" /run.sh
    CPUID=$((CPUID + 1))
done

