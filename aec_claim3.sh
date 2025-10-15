#!/bin/bash

set -e

TARGETS=$(ls ./02-profuzzbench-libafl/out-fizzle/)

cd ./02-profuzzbench-libafl/aflnet/

echo "Building aflnet libafl containers..."
./build_containers.sh
echo "Containers build!"

echo "Running aflnet libafl containers..."
./run_selected.sh 7200 $TARGETS
echo "Runs complete!"

cd ../preload/


echo "Running preload libafl containers..."
./build_containers.sh
echo "Containers built!"

echo "Running preload libafl containers..."
./run_selected.sh 7200 $TARGETS
echo "Runs complete!"

echo "Waiting 2 hours for target completion..."
sleep 7300

./gather_selected.sh $TARGETS
cd ../aflnet/
./gather_selected.sh $TARGETS

cd ../../

graph-scripts/graph_coverage.py

