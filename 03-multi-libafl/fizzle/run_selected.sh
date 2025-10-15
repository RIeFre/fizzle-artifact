#!/bin/bash

CPUID=2

set -e

FUZZ_TIMEOUT=$1
shift

for TARGET in $@; do
    docker run -dit --env FUZZ_TIMEOUT=$FUZZ_TIMEOUT --name="$TARGET-libafl-fizzle" --cpus=1 --cpuset-cpus="$CPUID" "$TARGET-libafl-fizzle" /run.sh
    CPUID=$((CPUID + 1))
done

