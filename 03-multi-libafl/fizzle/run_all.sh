#!/bin/bash

CPUID=80

set -e

for TARGET in filezilla mariadb redis unbound; do
    for i in $(seq 0 9); do
        docker run -dit --name="$TARGET-libafl-fizzle-0$i" --cpus=1 --cpuset-cpus="$CPUID" "$TARGET-libafl-fizzle" /run.sh
        sleep 5
        CPUID=$((CPUID + 1))
    done
done

