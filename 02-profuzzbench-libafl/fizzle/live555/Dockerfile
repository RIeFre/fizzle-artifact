FROM libafl-base

ENV WORKDIR="/home/ubuntu/experiments"

WORKDIR /home/ubuntu
RUN mkdir $WORKDIR

RUN cp /profuzzbench/subjects/RTSP/Live555/fuzzing.patch ${WORKDIR}/fuzzing.patch \
    && cp /profuzzbench/subjects/RTSP/Live555/gcov.patch ${WORKDIR}/gcov.patch

# Download and compile Live555 for fuzzing
RUN cd $WORKDIR && \
    git clone https://github.com/rgaufman/live555.git && \
    cd live555 && \
    git checkout ceeb4f4 && \
    patch -p1 < $WORKDIR/fuzzing.patch && \
    ./genMakefiles linux && \
    CC=afl-clang-fast make clean all $MAKE_OPT || make all

# Set up Live555 for fuzzing
RUN git clone https://github.com/profuzzbench/aflnet.git

RUN cd ${WORKDIR}/live555/testProgs && \
    cp /home/ubuntu/aflnet/tutorials/live555/sample_media_sources/*.* ./

# Download and compile Live555 for coverage analysis
RUN cd $WORKDIR && \
    git clone https://github.com/rgaufman/live555.git live555-cov && \
    cd live555-cov && \
    git checkout ceeb4f4 && \
    patch -p1 < $WORKDIR/gcov.patch && \
    ./genMakefiles linux && \
    make CFLAGS="-fprofile-arcs -ftest-coverage" CPPFLAGS="-fprofile-arcs -ftest-coverage" CXXFLAGS="-fprofile-arcs -ftest-coverage" LDFLAGS="-fprofile-arcs -ftest-coverage" clean all

# Set up Live555 for coverage analysis
RUN cd ${WORKDIR}/live555-cov/testProgs && \
    cp /home/ubuntu/aflnet/tutorials/live555/sample_media_sources/*.* ./ && \
    cp /profuzzbench/subjects/RTSP/Live555/kill-server.sh ${WORKDIR}/kill-server && \
    cp -r /profuzzbench/subjects/RTSP/Live555/in-rtsp ${WORKDIR}/in-rtsp && \
    cp -r /profuzzbench/subjects/RTSP/Live555/cov_script.sh ${WORKDIR}/cov_script && \
    cp -r /profuzzbench/subjects/RTSP/Live555/run.sh ${WORKDIR}/run

USER root

COPY ./02-profuzzbench-libafl/fizzle/live555/Fizzle.toml /fizzle/fizzle/Fizzle.toml
RUN cd /fizzle && cargo build --release

COPY ./02-profuzzbench-libafl/fizzle/live555/run.sh /run.sh

# Resolves frequent crash based off of missing file (CVE already filed in 2021)
WORKDIR /home/ubuntu/experiments/live555/testProgs

