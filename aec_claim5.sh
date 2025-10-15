#!/bin/bash

set -e

cd ./02-profuzzbench-libafl/

for impl in exim openssh kamailio tinydtls bftpd dcmtk dnsmasq lightftp live555 openssl proftpd pureftpd
do
    for fuzzer in fizzle aflnet preload
    do
        if [ ! -d "./out-$fuzzer/$impl" ]
        then
            cd "./$fuzzer/"

            ./run_selected.sh 300 $impl
	    echo "Running $fuzzer-$impl..."
	    cd ../
        fi
    done

    sleep 330
    for fuzzer in fizzle aflnet preload
    do
        if [ ! -d "./out-$fuzzer/$impl" ]
        then
            cd "./$fuzzer/"
            ./gather_selected.sh $impl
	    cd ../
	fi
    done
done

cd ../
./graph-scripts/graph_execution_speed.py

