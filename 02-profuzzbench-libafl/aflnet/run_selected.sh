#!/bin/bash

CPUID=4

TIMEOUT=$1
shift

set -e

for TARGET in $@; do
    docker run -dit --env FUZZ_TIMEOUT=$TIMEOUT --name="$TARGET-libafl-aflnet" --cpus=1 --cpuset-cpus="$CPUID" "$TARGET-libafl-aflnet" /run.sh
    sleep 5
    CPUID=$((CPUID + 1))
done

