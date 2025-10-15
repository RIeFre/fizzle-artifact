#!/bin/bash

for TARGET in filezilla mariadb redis unbound; do
    for i in $(seq 0 9); do
        echo "gathering $TARGET $i..."
        docker cp $TARGET-libafl-preload-0$i:/out ../out-preload-multithreaded/$TARGET-libafl-preload-$i
    done
done

