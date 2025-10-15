FROM libafl-base

WORKDIR /home/ubuntu

# Set up environment variables for AFLNet
ENV WORKDIR="/home/ubuntu/experiments"

RUN mkdir $WORKDIR \
    && cp /profuzzbench/subjects/SIP/Kamailio/kamailio.patch ${WORKDIR}/kamailio.patch \
    && cp /profuzzbench/subjects/SIP/Kamailio/pjsip.patch ${WORKDIR}/pjsip.patch

RUN apt-get update && \
    apt-get -y install \
    bison \
    flex

# Download and compile Kamalio for fuzzing
RUN cd $WORKDIR && \
    git clone https://github.com/kamailio/kamailio.git && \
    cd kamailio && \
    git checkout 2648eb3 && \
    patch -p1 < $WORKDIR/kamailio.patch && \
    CC=afl-clang-fast make MEMPKG=sys cfg && \
    CC=afl-clang-fast make all $MAKE_OPT

# Build SIP client to simulate the callee
RUN cd $WORKDIR && \
    git clone https://github.com/pjsip/pjproject.git && \
    cd pjproject && \
    git checkout bba95b8 && \
    patch -p1 < $WORKDIR/pjsip.patch && \
    ./configure && \
    make dep && make clean && make $MAKE_OPT

# Download and compile Kamalio for code coverage analysis
RUN cd $WORKDIR && \
    git clone https://github.com/kamailio/kamailio.git kamailio-gcov && \
    cd kamailio-gcov && \
    git checkout 2648eb3 && \
    patch -p1 < $WORKDIR/kamailio.patch && \
    make CC_EXTRA_OPTS="-fprofile-arcs -ftest-coverage" LD_EXTRA_OPTS="-fprofile-arcs -ftest-coverage" MEMPKG=sys cfg && \
    make CC_EXTRA_OPTS="-fprofile-arcs -ftest-coverage" LD_EXTRA_OPTS="-fprofile-arcs -ftest-coverage" all $MAKE_OPT

RUN cp -r /profuzzbench/subjects/SIP/Kamailio/in-sip ${WORKDIR}/in-sip \
    && cp /profuzzbench/subjects/SIP/Kamailio/cov_script.sh ${WORKDIR}/cov_script \
    && cp /profuzzbench/subjects/SIP/Kamailio/run_pjsip.sh ${WORKDIR}/run_pjsip \
    && cp /profuzzbench/subjects/SIP/Kamailio/kamailio-basic.cfg ${WORKDIR}/kamailio-basic.cfg \
    && cp /profuzzbench/subjects/SIP/Kamailio/StarWars3.wav ${WORKDIR}/StarWars3.wav


COPY ./02-profuzzbench-libafl/fizzle/kamailio/Fizzle.toml /fizzle/fizzle/Fizzle.toml
RUN cd /fizzle && cargo build --release

COPY ./02-profuzzbench-libafl/fizzle/kamailio/run.sh /run.sh
