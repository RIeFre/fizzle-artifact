#!/bin/bash

export NUM_CONTAINERS=10
export TIMEOUT=86400
export SKIPCOUNT=1
export TEST_TIMEOUT=5000

export TARGET_LIST=$1
export FUZZER_LIST="aflnet"
export PFBENCH=$(realpath ../../)

export CORES=$(( ($(nproc --all)/10)*10 ))
if [ "$CORES" -lt "10" ]; then
    echo "Error: must be run on a machine with at least 10 cores"
    exit 1
fi

export NUM_TESTS=$(( $(echo $FUZZER_LIST | sed "s/,/ /g" | wc -w)*10 ))
if [ "$FUZZER_LIST" == "all" ]; then
    export NUM_TESTS=13
elif [ $(echo $FUZZER_LIST | tr ',' '\n' | grep -c '^all$') -ne 0 ]; then
    echo "Error: 'all' must not be used in combination with other targets"
    exit 1
fi

if [ "$NUM_TESTS" -gt "$CORES" ]; then
    echo "Error: more targets specified than cores available--each target requires 10 cores."
    echo "Consider running tests individually or in smaller batches at ~24 hour increments (though make sure that coverage scripts fully finish before running the next batch to avoid tainting results)."
    exit 1
fi

if [[ "x$TARGET_LIST" == "x" ]] || [[ "x$FUZZER_LIST" == "x" ]]
then
    echo "Usage: $0 TARGET FUZZER"
    exit 1
fi

echo
echo "# NUM_CONTAINERS: ${NUM_CONTAINERS}"
echo "# TIMEOUT: ${TIMEOUT} s"
echo "# SKIPCOUNT: ${SKIPCOUNT}"
echo "# TEST TIMEOUT: ${TEST_TIMEOUT} ms"
echo "# TARGET LIST: ${TARGET_LIST}"
echo "# FUZZER LIST: ${FUZZER_LIST}"
echo

if [ "$#" -gt "1" ]; then
    export CORE_IDX=$2
else
    export CORE_IDX=0
fi

for FUZZER in $(echo $FUZZER_LIST | sed "s/,/ /g")
do

    for TARGET in $(echo $TARGET_LIST | sed "s/,/ /g")
    do
        echo
        echo "***** RUNNING $FUZZER ON $TARGET *****"
        echo

##### FTP #####

        if [[ $TARGET == "lightftp" ]] || [[ $TARGET == "all" ]]
        then

            cd $PFBENCH
            mkdir results-lightftp

            if [[ $FUZZER == "aflnet" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s lightftp-aflnet -d ./scripts/execution/profuzzbench_exec_common_pin.sh lightftp-aflnet $NUM_CONTAINERS results-lightftp aflnet out-lightftp-aflnet "-P FTP -D 10000 -q 3 -s 3 -E -K -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "stateafl" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s lightftp-stateafl -d ./scripts/execution/profuzzbench_exec_common_pin.sh lightftp-stateafl $NUM_CONTAINERS results-lightftp stateafl out-lightftp-stateafl "-P FTP -D 10000 -q 3 -s 3 -E -K -m none -u /home/ubuntu/experiments/LightFTP/Source/Release/fftp -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "aflnwe" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s lightftp-aflnwe -d ./scripts/execution/profuzzbench_exec_common_pin.sh lightftp-aflnet $NUM_CONTAINERS results-lightftp aflnwe out-lightftp-aflnwe "-D 10000 -K -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi
            export CORE_IDX=$((CORE_IDX+1))
            sleep 30 # Give 30 seconds for the tests to set up before starting the next batch
        fi


        if [[ $TARGET == "bftpd" ]] || [[ $TARGET == "all" ]]
        then

            cd $PFBENCH
            mkdir results-bftpd

            if [[ $FUZZER == "aflnet" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s bftpd-aflnet -d ./scripts/execution/profuzzbench_exec_common_pin.sh bftpd-aflnet $NUM_CONTAINERS results-bftpd aflnet out-bftpd-aflnet "-m none -P FTP -D 10000 -q 3 -s 3 -E -K -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "stateafl" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s bftpd-stateafl -d ./scripts/execution/profuzzbench_exec_common_pin.sh bftpd-stateafl $NUM_CONTAINERS results-bftpd stateafl out-bftpd-stateafl "-m none -P FTP -D 10000 -q 3 -s 3 -E -K -u /home/ubuntu/experiments/bftpd/bftpd -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "aflnwe" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s bftpd-aflnwe -d ./scripts/execution/profuzzbench_exec_common_pin.sh bftpd-aflnet $NUM_CONTAINERS results-bftpd aflnwe out-bftpd-aflnwe "-m none -D 10000 -K -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi
            export CORE_IDX=$((CORE_IDX+1))
            sleep 30 # Give 30 seconds for the tests to set up before starting the next batch
        fi


        if [[ $TARGET == "proftpd" ]] || [[ $TARGET == "all" ]]
        then

            cd $PFBENCH
            mkdir results-proftpd

            if [[ $FUZZER == "aflnet" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s proftpd-aflnet -d ./scripts/execution/profuzzbench_exec_common_pin.sh proftpd-aflnet $NUM_CONTAINERS results-proftpd aflnet out-proftpd-aflnet "-m none -P FTP -D 10000 -q 3 -s 3 -E -K -t $TEST_TIMEOUT+" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "stateafl" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s proftpd-stateafl -d ./scripts/execution/profuzzbench_exec_common_pin.sh proftpd-stateafl $NUM_CONTAINERS results-proftpd stateafl out-proftpd-stateafl "-m none -P FTP -D 10000 -q 3 -s 3 -E -K -u /home/ubuntu/experiments/proftpd/proftpd -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "aflnwe" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s proftpd-aflnwe -d ./scripts/execution/profuzzbench_exec_common_pin.sh proftpd-aflnet $NUM_CONTAINERS results-proftpd aflnwe out-proftpd-aflnwe "-m none -D 10000 -K -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi
            export CORE_IDX=$((CORE_IDX+1))
            sleep 30 # Give 30 seconds for the tests to set up before starting the next batch
        fi

        if [[ $TARGET == "pure-ftpd" ]] || [[ $TARGET == "all" ]]
        then

            cd $PFBENCH
            mkdir results-pure-ftpd

            if [[ $FUZZER == "aflnet" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s pureftpd-aflnet -d ./scripts/execution/profuzzbench_exec_common_pin.sh pureftpd-aflnet $NUM_CONTAINERS results-pure-ftpd aflnet out-pure-ftpd-aflnet "-m none -P FTP -D 10000 -q 3 -s 3 -E -K -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
                fi

            if [[ $FUZZER == "stateafl" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s pureftpd-stateafl -d ./scripts/execution/profuzzbench_exec_common_pin.sh pure-ftpd-stateafl $NUM_CONTAINERS results-pure-ftpd stateafl out-pure-ftpd-stateafl "-m none -P FTP -D 10000 -q 3 -s 3 -E -K -u /home/ubuntu/experiments/pure-ftpd/src/pure-ftpd -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
                fi

            if [[ $FUZZER == "aflnwe" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s pureftpd-aflnwe -d ./scripts/execution/profuzzbench_exec_common_pin.sh pureftpd-aflnet $NUM_CONTAINERS results-pure-ftpd aflnwe out-pure-ftpd-aflnwe "-m none -D 10000 -K -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi
            export CORE_IDX=$((CORE_IDX+1))
            sleep 30 # Give 30 seconds for the tests to set up before starting the next batch
        fi


##### SMTP #####

        if [[ $TARGET == "exim" ]] || [[ $TARGET == "all" ]]
        then

            cd $PFBENCH
            mkdir results-exim

            if [[ $FUZZER == "aflnet" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s exim-aflnet -d ./scripts/execution/profuzzbench_exec_common_pin.sh exim-aflnet $NUM_CONTAINERS results-exim aflnet out-exim-aflnet "-P SMTP -D 10000 -q 3 -s 3 -E -K -W 100 -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "stateafl" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s exim-stateafl -d ./scripts/execution/profuzzbench_exec_common_pin.sh exim-stateafl $NUM_CONTAINERS results-exim stateafl out-exim-stateafl "-P SMTP -D 10000 -q 3 -s 3 -E -K -W 100 -m none -u /home/ubuntu/experiments/exim/src/build-Linux-x86_64/exim -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "aflnwe" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s exim-aflnwe -d ./scripts/execution/profuzzbench_exec_common_pin.sh exim-aflnet $NUM_CONTAINERS results-exim aflnwe out-exim-aflnwe "-D 10000 -K -W 100 -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi
            export CORE_IDX=$((CORE_IDX+1))
            sleep 30 # Give 30 seconds for the tests to set up before starting the next batch
        fi



##### DNS #####

        if [[ $TARGET == "dnsmasq" ]] || [[ $TARGET == "all" ]]
        then
            cd $PFBENCH
            mkdir results-dnsmasq

            if [[ $FUZZER == "aflnet" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s dnsmasq-aflnet -d ./scripts/execution/profuzzbench_exec_common_pin.sh dnsmasq-aflnet $NUM_CONTAINERS results-dnsmasq aflnet out-dnsmasq-aflnet "-P DNS -D 10000 -K -R -q 3 -s 3 -E -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "stateafl" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s dnsmasq-stateafl -d ./scripts/execution/profuzzbench_exec_common_pin.sh dnsmasq-stateafl $NUM_CONTAINERS results-dnsmasq stateafl out-dnsmasq-stateafl "-P DNS -D 10000 -K -R -q 3 -s 3 -E -m none -u /home/ubuntu/experiments/dnsmasq/src/dnsmasq -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "aflnwe" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s dnsmasq-aflnwe -d ./scripts/execution/profuzzbench_exec_common_pin.sh dnsmasq-aflnet $NUM_CONTAINERS results-dnsmasq aflnwe out-dnsmasq-aflnwe "-D 10000 -K -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi
            export CORE_IDX=$((CORE_IDX+1))
            sleep 30 # Give 30 seconds for the tests to set up before starting the next batch
        fi


##### RTSP #####

        if [[ $TARGET == "live555" ]] || [[ $TARGET == "all" ]]
        then
            cd $PFBENCH
            mkdir results-live555

            if [[ $FUZZER == "aflnet" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s live555-aflnet -d ./scripts/execution/profuzzbench_exec_common_pin.sh live555-aflnet $NUM_CONTAINERS results-live555 aflnet out-live555-aflnet "-P RTSP -D 10000 -q 3 -s 3 -E -K -R -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "stateafl" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s live555-stateafl -d ./scripts/execution/profuzzbench_exec_common_pin.sh live555-stateafl $NUM_CONTAINERS results-live555 stateafl out-live555-stateafl "-P RTSP -D 10000 -q 3 -s 3 -E -K -R -m none -u /home/ubuntu/experiments/live555/testProgs/testOnDemandRTSPServer -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "aflnwe" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s live555-aflnwe -d ./scripts/execution/profuzzbench_exec_common_pin.sh live555-aflnet $NUM_CONTAINERS results-live555 aflnwe out-live555-aflnwe "-D 10000 -K -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi
            export CORE_IDX=$((CORE_IDX+1))
            sleep 30 # Give 30 seconds for the tests to set up before starting the next batch
        fi


##### SIP #####

        if [[ $TARGET == "kamailio" ]] || [[ $TARGET == "all" ]]
        then
            cd $PFBENCH
            mkdir results-kamailio

            if [[ $FUZZER == "aflnet" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s kamailio-aflnet -d ./scripts/execution/profuzzbench_exec_common_pin.sh kamailio-aflnet $NUM_CONTAINERS results-kamailio aflnet out-kamailio-aflnet "-m none -P SIP -l 5061 -D 50000 -q 3 -s 3 -E -K -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "stateafl" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s kamailio-stateafl -d ./scripts/execution/profuzzbench_exec_common_pin.sh kamailio-stateafl $NUM_CONTAINERS results-kamailio stateafl out-kamailio-stateafl "-m none -P SIP -l 5061 -D 50000 -q 3 -s 3 -E -K -u /home/ubuntu/experiments/kamailio/src/kamailio -U /home/ubuntu/experiments/kamailio/ -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "aflnwe" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s kamailio-aflnwe -d ./scripts/execution/profuzzbench_exec_common_pin.sh kamailio-aflnet $NUM_CONTAINERS results-kamailio aflnwe out-kamailio-aflnwe "-m none -D 50000 -K -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi
            export CORE_IDX=$((CORE_IDX+1))
            sleep 30 # Give 30 seconds for the tests to set up before starting the next batch
        fi


##### SSH #####

        if [[ $TARGET == "openssh" ]] || [[ $TARGET == "all" ]]
        then
            cd $PFBENCH
            mkdir results-openssh

            if [[ $FUZZER == "aflnet" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s openssh-aflnet -d ./scripts/execution/profuzzbench_exec_common_pin.sh openssh-aflnet $NUM_CONTAINERS results-openssh aflnet out-openssh-aflnet "-P SSH -D 10000 -q 3 -s 3 -E -K -W 10 -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "stateafl" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s openssh-stateafl -d ./scripts/execution/profuzzbench_exec_common_pin.sh openssh-stateafl $NUM_CONTAINERS results-openssh stateafl out-openssh-stateafl "-P SSH -D 10000 -q 3 -s 3 -E -K -W 10 -l 30000 -e 20000 -m none -u /home/ubuntu/experiments/openssh/sshd -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "aflnwe" ]] || [[ $FUZZER == "all" ]]
                then
                tmux new-session -s openssh-aflnwe -d ./scripts/execution/profuzzbench_exec_common_pin.sh openssh-aflnet $NUM_CONTAINERS results-openssh aflnwe out-openssh-aflnwe "-D 10000 -K -W 10 -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi
            export CORE_IDX=$((CORE_IDX+1))
            sleep 30 # Give 30 seconds for the tests to set up before starting the next batch
        fi


##### TLS #####

        if [[ $TARGET == "openssl" ]] || [[ $TARGET == "all" ]]
        then
            cd $PFBENCH
            mkdir results-openssl

            if [[ $FUZZER == "aflnet" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s openssl-aflnet -d ./scripts/execution/profuzzbench_exec_common_pin.sh openssl-aflnet $NUM_CONTAINERS results-openssl aflnet out-openssl-aflnet "-P TLS -D 10000 -q 3 -s 3 -E -K -R -W 100 -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "stateafl" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s openssl-stateafl -d ./scripts/execution/profuzzbench_exec_common_pin.sh openssl-stateafl $NUM_CONTAINERS results-openssl stateafl out-openssl-stateafl "-P TLS -D 10000 -q 3 -s 3 -E -K -R -W 100 -m none -u /home/ubuntu/experiments/openssl/apps/openssl -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "aflnwe" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s openssl-aflnwe -d ./scripts/execution/profuzzbench_exec_common_pin.sh openssl-aflnet $NUM_CONTAINERS results-openssl aflnwe out-openssl-aflnwe "-D 10000 -K -W 100 -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi
            export CORE_IDX=$((CORE_IDX+1))
            sleep 30 # Give 30 seconds for the tests to set up before starting the next batch
        fi


##### DTLS #####

        if [[ $TARGET == "tinydtls" ]] || [[ $TARGET == "all" ]]
        then
            cd $PFBENCH
            mkdir results-tinydtls

            if [[ $FUZZER == "aflnet" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s tinydtls-aflnet -d ./scripts/execution/profuzzbench_exec_common_pin.sh tinydtls-aflnet $NUM_CONTAINERS results-tinydtls aflnet out-tinydtls-aflnet "-P DTLS12 -D 10000 -q 3 -s 3 -E -K -W 30 -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "stateafl" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s tinydtls-stateafl -d ./scripts/execution/profuzzbench_exec_common_pin.sh tinydtls-stateafl $NUM_CONTAINERS results-tinydtls stateafl out-tinydtls-stateafl "-P DTLS12 -D 10000 -q 3 -s 3 -E -K -W 30 -m none -u /home/ubuntu/experiments/tinydtls/tests/dtls-server -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "aflnwe" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s tinydtls-aflnwe -d ./scripts/execution/profuzzbench_exec_common_pin.sh tinydtls-aflnet $NUM_CONTAINERS results-tinydtls aflnwe out-tinydtls-aflnwe "-D 10000 -K -W 30 -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi
            export CORE_IDX=$((CORE_IDX+1))
            sleep 30 # Give 30 seconds for the tests to set up before starting the next batch
        fi

##### DICOM #####

        if [[ $TARGET == "dcmtk" ]] || [[ $TARGET == "all" ]]
        then

            cd $PFBENCH
            mkdir results-dcmtk

            if [[ $FUZZER == "aflnet" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s dcmtk-aflnet -d ./scripts/execution/profuzzbench_exec_common_pin.sh dcmtk-aflnet $NUM_CONTAINERS results-dcmtk aflnet out-dcmtk-aflnet "-P DICOM -D 10000 -E -K -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "stateafl" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s dcmtk-stateafl -d ./scripts/execution/profuzzbench_exec_common_pin.sh dcmtk-stateafl $NUM_CONTAINERS results-dcmtk stateafl out-dcmtk-stateafl "-P DICOM -D 10000 -E -K -m none -u /home/ubuntu/experiments/dcmtk/build/bin/dcmqrscp -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "aflnwe" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s dcmtk-aflnwe -d ./scripts/execution/profuzzbench_exec_common_pin.sh dcmtk-aflnet $NUM_CONTAINERS results-dcmtk aflnwe out-dcmtk-aflnwe "-D 10000 -K -m none -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi
            export CORE_IDX=$((CORE_IDX+1))
            sleep 30 # Give 30 seconds for the tests to set up before starting the next batch
        fi


##### DAAPD #####

        if [[ $TARGET == "forked-daapd" ]] || [[ $TARGET == "all" ]]
        then

            cd $PFBENCH
            mkdir results-forked-daapd

            if [[ $FUZZER == "aflnet" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s daapd-aflnet -d ./scripts/execution/profuzzbench_exec_common_pin.sh daapd-aflnet $NUM_CONTAINERS results-forked-daapd aflnet out-forked-daapd-aflnet "-P HTTP -D 200000 -m none -q 3 -s 3 -E -K -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "stateafl" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s daapd-stateafl -d ./scripts/execution/profuzzbench_exec_common_pin.sh forked-daapd-stateafl $NUM_CONTAINERS results-forked-daapd stateafl out-forked-daapd-stateafl "-P HTTP -D 200000 -m none -q 3 -s 3 -E -K -u /home/ubuntu/experiments/forked-daapd/src/forked-daapd -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi

            if [[ $FUZZER == "aflnwe" ]] || [[ $FUZZER == "all" ]]
            then
                tmux new-session -s daapd-aflnwe -d ./scripts/execution/profuzzbench_exec_common_pin.sh daapd-aflnet $NUM_CONTAINERS results-forked-daapd aflnwe out-forked-daapd-aflnwe "-D 200000 -m none -K -t $TEST_TIMEOUT" $TIMEOUT $SKIPCOUNT $CORE_IDX
            fi
            export CORE_IDX=$((CORE_IDX+1))
            sleep 30 # Give 30 seconds for the tests to set up before starting the next batch
        fi

        if [[ $TARGET == "all" ]]
        then
            # Quit loop -- all fuzzers and targets have already been executed
            exit
        fi
    done
done

