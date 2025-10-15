#!/bin/bash

set -e

cd ./02-profuzzbench-libafl/
./build_base.sh

cd ./fizzle/

echo "Building Fizzle docker containers for ProFuzzBench..."
./build_containers.sh
echo "Fizzle docker containers built."

echo "Randomly selecting two Fig.5 implementations..."
# Randomly select one of these four servers to evaluate:
focus_impls=("exim" "openssh" "kamailio" "tinydtls")
index1=$(($RANDOM % 4))
index2=$((($index1 + 1 + ($RANDOM % 3)) % 4))
selected=${focus_impls[ $index1 ]}
selected2=${focus_impls[ $index2 ]}
echo "Selected $selected and $selected2."

to_test="$selected $selected2"
remaining=("bftpd" "dcmtk" "dnsmasq" "lightftp" "live555" "openssl" "proftpd" "pureftpd")

echo "Randomly selecting two other ProFuzzBench implementations..."
index1=$(($RANDOM % 8))
index2=$((($index1 + 1 + ($RANDOM % 7)) % 8))
selected3=(${remaining[ $index1 ]})
selected4=(${remaining[ $index2 ]})
to_test+=" $selected3"
to_test+=" $selected4"
echo "Selected $selected3 and $selected4."

echo "to_test=$to_test"

echo "Running fuzzing campaigns for 2 hours..."
./run_selected.sh 7200 $to_test

sleep 7300

echo "Fuzzing campaigns complete; gathering files..."
./gather_selected.sh $to_test

cd ../
for TARGET in $to_test
do
    ls out-fizzle/$TARGET/queue/ | tail -n 1 | awk -F "\"*,\"*" '{print $5}' > ../results/claim1-$TARGET-stability.txt
done

echo "Done! Counts of each of the targets' number of unstable edges can be found in results/claim1-<target>-stability.txt (each should be zero)"

