FROM libafl-base

USER ubuntu
WORKDIR /home/ubuntu

# Set up environment variables for AFLNet
ENV WORKDIR="/home/ubuntu/experiments"

RUN mkdir $WORKDIR && \
    cp /profuzzbench/subjects/TLS/OpenSSL/key.pem ${WORKDIR}/key.pem && \
    cp /profuzzbench/subjects/TLS/OpenSSL/cert.pem ${WORKDIR}/cert.pem && \
    cp /profuzzbench/subjects/TLS/OpenSSL/rand.patch ${WORKDIR}/rand.patch

# Download and compile OpenSSL for fuzzing
RUN cd ${WORKDIR} && \
    git clone https://github.com/openssl/openssl.git && \
    cd openssl && \
    cp ${WORKDIR}/*.pem ./ && \
    git checkout 0437435a && \
    patch -p1 < ${WORKDIR}/rand.patch && \
    CC=afl-clang-fast ./config no-shared --with-rand-seed=none && \
    CC=afl-clang-fast make include/openssl/configuration.h include/openssl/opensslv.h include/crypto/bn_conf.h include/crypto/dso_conf.h && \
    CC=afl-clang-fast make apps/openssl $MAKE_OPT

# Download and compile OpenSSL for coverage analysis
RUN cd ${WORKDIR} && \
    git clone https://github.com/openssl/openssl.git openssl-gcov && \
    cd openssl-gcov && \
    cp ${WORKDIR}/*.pem ./ && \
    git checkout 0437435a && \
    patch -p1 < ${WORKDIR}/rand.patch && \
    CFLAGS="-fprofile-arcs -ftest-coverage" LDFLAGS="-fprofile-arcs -ftest-coverage" ./config no-shared --with-rand-seed=none && \
    CFLAGS="-fprofile-arcs -ftest-coverage" LDFLAGS="-fprofile-arcs -ftest-coverage" make include/openssl/configuration.h include/openssl/opensslv.h include/crypto/bn_conf.h include/crypto/dso_conf.h && \
    CFLAGS="-fprofile-arcs -ftest-coverage" LDFLAGS="-fprofile-arcs -ftest-coverage" make apps/openssl $MAKE_OPT

RUN cp -r /profuzzbench/subjects/TLS/OpenSSL/in-tls ${WORKDIR}/in-tls && \
    cp /profuzzbench/subjects/TLS/OpenSSL/tls.dict ${WORKDIR}/tls.dict && \
    cp /profuzzbench/subjects/TLS/OpenSSL/cov_script.sh ${WORKDIR}/cov_script && \
    cp /profuzzbench/subjects/TLS/OpenSSL/run.sh ${WORKDIR}/run

USER root

COPY ./02-profuzzbench-libafl/fizzle/openssl/Fizzle.toml /fizzle/fizzle/Fizzle.toml
RUN cd /fizzle && cargo build --release

COPY ./02-profuzzbench-libafl/fizzle/openssl/run.sh /run.sh

