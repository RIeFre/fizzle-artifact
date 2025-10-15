#!/bin/bash

set -e

POTENTIAL_TARGETS=("unbound" "redis")

index=$(($RANDOM % 2))
TARGET=${POTENTIAL_TARGETS[ $index ]}
echo "Selected $TARGET."

cd ./03-multi-libafl/
for fuzzer in "aflnet" "fizzle" "fizzlesport" "preload"
do
    cd "./$fuzzer/"
    ./build_containers.sh
    ./run_selected.sh 7200 $TARGET
    cd "../"
done

sleep 7300

for fuzzer "aflnet" "fizzle" "fizzlesport" "preload"
do
    cd "./$fuzzer/"
    ./gather_selected.sh $TARGET
    cd "../"
done

cd ../
./graph-scripts/graph_coverage_multithread.py




