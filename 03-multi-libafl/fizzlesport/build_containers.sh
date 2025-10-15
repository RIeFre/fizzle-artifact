#!/bin/bash

set -e

for TARGET in filezilla mariadb redis unbound; do
    docker build -f ./$TARGET/Dockerfile -t $TARGET-libafl-fizzlesport ../../
done

