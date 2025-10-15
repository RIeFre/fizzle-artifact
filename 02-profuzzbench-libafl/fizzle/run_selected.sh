#!/bin/bash

set -e

if [ $# -eq 0 ]
then
    echo "Usage: ./run_selected.sh <timeout>, <target1>[, <target2> ...]"
    exit 1
fi

TIMEOUT=$1
shift

CPUID=0

set -e

for TARGET in "$@"; do
    docker run -dit --env FUZZ_TIMEOUT=$TIMEOUT --name="$TARGET-libafl-fizzle" --cpus=1 --cpuset-cpus="$CPUID" "$TARGET-libafl-fizzle" /bin/bash /run.sh
    sleep 5
    CPUID=$((CPUID + 1))
done

