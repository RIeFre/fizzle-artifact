#!/bin/bash

set -e

export TIMEOUT=10800 # 3 hours
export SKIPCOUNT=1
export TEST_TIMEOUT="2000+"

export NUM_CONTAINERS=4
export TARGET="bftpd"
export FUZZER="aflnet"
export PFBENCH=$(realpath ../../profuzzbench)

echo
echo "# NUM_CONTAINERS: ${NUM_CONTAINERS}"
echo "# TIMEOUT: ${TIMEOUT} s"
echo "# SKIPCOUNT: ${SKIPCOUNT}"
echo "# TEST TIMEOUT: ${TEST_TIMEOUT} ms"
echo "# TARGET LIST: ${TARGET_LIST}"
echo "# FUZZER LIST: ${FUZZER_LIST}"
echo

export CORE_IDX=0

echo
echo "***** RUNNING $FUZZER ON $TARGET *****"
echo

cd ../../

./01-profuzzbench-original/aflnet/profuzzbench/scripts/execution/profuzzbench_exec_common_pin.sh bftpd-aflnet $NUM_CONTAINERS results aflnet out-bftpd-aflnet "-m none -P FTP -D 10000 -q 3 -s 3 -E -K -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX

cd results/

for i in $(seq 1 4); do
    tar -xzf out-bftpd-aflnet_$i.tar.gz
    mv out-bftpd-aflnet out-bftpd-aflnet_$i
    rm out-bftpd-aflnet_$i.tar.gz
done


echo "All done!"
