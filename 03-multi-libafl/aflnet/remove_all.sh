#!/bin/bash

for TARGET in mariadb redis filezilla unbound; do
    for i in $(seq 0 9); do
        docker rm $TARGET-libafl-aflnet-0$i
    done
done

