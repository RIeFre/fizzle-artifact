
PROTO=$1
IN_DIR=$2
shift 2
TARGET=$@

cargo run --release -- -D 1500000 -K -t 20000 --repr --terminate-child-signal=9 --protocol $PROTO --input-dir=$IN_DIR -o /out-repr -W 1500 -w 1500000 --close-delay=1500 -- $TARGET
