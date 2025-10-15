#!/bin/bash

set -e

mkdir ../out-fizzle/

for TARGET in $@; do
    echo "copying $TARGET..."
    docker cp $TARGET-libafl-fizzle:/out ../out-fizzle/$TARGET
done

