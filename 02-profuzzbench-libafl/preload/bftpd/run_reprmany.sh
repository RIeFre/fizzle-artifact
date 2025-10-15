export AFL_DEFER_FORKSRV=1
export AFL_NO_AFFINITY=1
export FIZZLE_SINGLEPROCESS=1
export AFL_PRELOAD=/fizzle/target/release/libfizzle.so 
timeout -k 0 --preserve-status 10800 afl-fuzz -i '/home/ubuntu/experiments/in-ftp/' -o '/out/' -s 3735928559 -t 2000 -m 0 -- /home/ubuntu/experiments/bftpd/bftpd -D -c /home/ubuntu/experiments/basic.conf
