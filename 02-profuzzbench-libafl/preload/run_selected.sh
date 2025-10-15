#!/bin/bash

CPUID=0

TIMEOUT=$1
shift

set -e

for TARGET in $@; do
    docker run -dit --env FUZZ_TIMEOUT=$TIMEOUT --name="$TARGET-libafl-preload" --cpus=1 --cpuset-cpus="$CPUID" "$TARGET-libafl-preload" /bin/bash /run.sh
    sleep 5
    CPUID=$((CPUID + 1))
done

