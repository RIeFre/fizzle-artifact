#!/bin/bash

for TARGET in filezilla redis unbound mariadb; do
    for i in $(seq 0 9); do
        echo copying $TARGET $i...
        docker cp $TARGET-libafl-aflnet-0$i:/out ../out-aflnet-multithreaded/$TARGET-libafl-aflnet-$i
    done
done

