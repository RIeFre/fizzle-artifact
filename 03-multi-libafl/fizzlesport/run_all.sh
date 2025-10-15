#!/bin/bash

CPUID=40

set -e

for TARGET in filezilla mariadb redis unbound; do
    for i in $(seq 0 9); do
        docker run -dit --name="$TARGET-libafl-fizzlesport-0$i" --cpus=1 --cpuset-cpus="$CPUID" "$TARGET-libafl-fizzlesport" /run.sh
        sleep 5
        CPUID=$((CPUID + 1))
    done
done

