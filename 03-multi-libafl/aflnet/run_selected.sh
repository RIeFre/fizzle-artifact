#!/bin/bash

CPUID=0

set -e

FUZZ_TIMEOUT=$1
shift

for TARGET in $@; do
    docker run -dit --env FUZZ_TIMEOUT=$FUZZ_TIMEOUT --name="$TARGET-libafl-aflnet" --cpus=1 --cpuset-cpus="$CPUID" "$TARGET-libafl-aflnet" /run.sh
    CPUID=$((CPUID + 1))
done

