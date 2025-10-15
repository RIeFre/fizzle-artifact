#!/bin/bash

set -e

echo "Preparing ProFuzzBench docker containers for AFLNet..."
cd ./01-profuzzbench-original/aflnet/
./prepare.sh
echo "Preparation complete."

cd ../../profuzzbench/subjects/FTP/BFTPD
docker build . -t bftpd-aflnet

cd ../../../..//01-profuzzbench-original/aflnet/

echo "Running bftpd repr experiments (will take ~3 hours...)"
./bftpd_repr.sh

cd ../../

./graph-scripts/graph_first_crash.py

echo "Results should be found in results/claim2_first_crash.pdf"
