FROM libafl-base

# Use ubuntu as default username
USER ubuntu
WORKDIR /home/ubuntu

# Set up environment variables for AFLNet
ENV WORKDIR="/home/ubuntu/experiments"

RUN mkdir $WORKDIR \
    && cp /profuzzbench/subjects/DTLS/TinyDTLS/gcov.patch ${WORKDIR}/gcov.patch

# Download and compile TinyDTLS for fuzzing
RUN cd $WORKDIR && \
    git clone https://github.com/assist-project/tinydtls-fuzz.git tinydtls && \
    cd tinydtls && \
    git checkout 06995d4 && \
    cd tests && \
    echo "extern struct tm *localtime_r (const time_t *__restrict __timer, struct tm *__restrict __tp) __THROW;" >> ../dtls-support.h && \
    make clean && \
    CC=afl-clang-fast make ../libtinydtls.a $MAKE_OPT && \
    CC=afl-clang-fast make $MAKE_OPT

# Download and compile TinyDTLS for coverage analysis
RUN cd $WORKDIR && \
    git clone https://github.com/assist-project/tinydtls-fuzz.git tinydtls-gcov && \
    cd tinydtls-gcov && \
    git checkout 06995d4 && \
    patch -p1 < $WORKDIR/gcov.patch && \
    cd tests && \
    echo "extern struct tm *localtime_r (const time_t *__restrict __timer, struct tm *__restrict __tp) __THROW;" >> ../dtls-support.h && \
    cov=1 make clean && \
    cov=1 make ../libtinydtls.a $MAKE_OPT && \
    cov=1 make $MAKE_OPT

RUN cp -r /profuzzbench/subjects/DTLS/TinyDTLS/in-dtls ${WORKDIR}/in-dtls && \
    cp /profuzzbench/subjects/DTLS/TinyDTLS/cov_script.sh ${WORKDIR}/cov_script && \
    cp /profuzzbench/subjects/DTLS/TinyDTLS/run.sh ${WORKDIR}/run

USER root

COPY ./02-profuzzbench-libafl/fizzle/tinydtls/Fizzle.toml /fizzle/fizzle/Fizzle.toml
RUN cd /fizzle && cargo build --release

COPY ./02-profuzzbench-libafl/fizzle/tinydtls/run.sh /run.sh

