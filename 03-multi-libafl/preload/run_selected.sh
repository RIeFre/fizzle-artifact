#!/bin/bash

CPUID=6

set -e

FUZZ_TIMEOUT=$1
shift

for TARGET in $@; do
    docker run -dit --env FUZZ_TIMEOUT=$FUZZ_TIMEOUT --name="$TARGET-libafl-preload" --cpus=1 --cpuset-cpus="$CPUID" "$TARGET-libafl-preload" /run.sh
    CPUID=$((CPUID + 1))
done

