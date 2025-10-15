#!/bin/bash

for TARGET in filezilla mariadb redis unbound; do
    for i in $(seq 0 9); do
        echo gathering $TARGET $i...
        docker cp $TARGET-libafl-fizzle-0$i:/out ../out-fizzle-multithreaded/$TARGET-libafl-fizzle-$i
    done
done

