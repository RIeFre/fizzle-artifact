export AFL_NO_AFFINITY=1
export AFL_PRELOAD=/ld_preload_fuzz.so
export NYX_NET_PORT=20220
export NYX_UDP_MODE=1

cd /libafl-fizzle-bench

timeout -k 0 --preserve-status $FUZZ_TIMEOUT cargo run --release -- -i '/home/ubuntu/experiments/in-dtls/' -o '/out/' -t 5000 --protocol DTLS -- /home/ubuntu/experiments/tinydtls/tests/dtls-server
