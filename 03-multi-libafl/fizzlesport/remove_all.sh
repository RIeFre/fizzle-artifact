#!/bin/bash

for TARGET in filezilla mariadb redis unbound; do
    for i in $(seq 0 9); do
        docker rm $TARGET-libafl-fizzlesport-0$i
    done
done

