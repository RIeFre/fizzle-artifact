#!/bin/bash

for TARGET in filezilla mariadb redis unbound; do
    for i in $(seq 0 9); do
        echo gathering $TARGET $i...
        docker cp $TARGET-libafl-fizzlesport-0$i:/out ../out-fizzlesport-multithreaded/$TARGET-libafl-fizzlesport-$i
    done
done

