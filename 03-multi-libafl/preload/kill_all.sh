#!/bin/bash

for TARGET in filezilla mariadb redis unbound; do
    for i in $(seq 0 9); do
        docker kill $TARGET-libafl-preload-0$i
    done
done

