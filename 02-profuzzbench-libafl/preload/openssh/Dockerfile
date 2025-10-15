FROM libafl-base

USER ubuntu
WORKDIR /home/ubuntu

# Import environment variable to pass as parameter to make (e.g., to make parallel builds with -j)
ARG MAKE_OPT

# Set up environment variables for AFLNet
ENV WORKDIR="/home/ubuntu/experiments"

RUN mkdir $WORKDIR

USER root
RUN apt-get update && \
    apt-get -y install sshpass
USER ubuntu

RUN cp /profuzzbench/subjects/SSH/OpenSSH/rand.patch ${WORKDIR}/rand.patch && \
    cp /profuzzbench/subjects/SSH/OpenSSH/rand.inc ${WORKDIR}/rand.inc

# Download and compile OpenSSL 1.0.2
# (for compatibility with older OpenSSH used in this benchmark)
RUN cd ${WORKDIR} && \
    git clone https://github.com/openssl/openssl openssl && \
    cd openssl && \
    git checkout 12ad22d && \
    ./Configure linux-x86_64-clang shared --prefix=$WORKDIR/openssl-install && \
    make $MAKE_OPT && \
    make install

ENV LD_LIBRARY_PATH="${WORKDIR}/openssl-install/lib"

# Download and compile OpenSSH for fuzzing
RUN cd ${WORKDIR} && \
    git clone https://github.com/vegard/openssh-portable.git openssh && \
    cd openssh && \
    git checkout 7cfea58 && \
    cp ${WORKDIR}/rand.inc . && \
    patch -p1 < ${WORKDIR}/rand.patch && \
    sed -i 's/__AFL_INIT();//g' ./sshd.c
    
RUN cd ${WORKDIR}/openssh && \
    autoreconf && \
    sed -i 's/cross_compiling=no/cross_compiling=yes/' configure
RUN cd ${WORKDIR}/openssh && \
    ./configure  --without-zlib-version-check \
    CC="afl-clang-fast" \
    CFLAGS="-g -O3 -I$WORKDIR/openssl-install/include" \
    --prefix=$PWD/install \
    --with-openssl=$WORKDIR/openssl-install \
    --with-ldflags="-L$WORKDIR/openssl-install/lib" \
    --with-privsep-path=$PWD/var-empty \
    --with-sandbox=no \
    --with-privsep-user=ubuntu 

RUN cd ${WORKDIR}/openssh && \
    make $MAKE_OPT && \
    make install

RUN cp -r /profuzzbench/subjects/SSH/OpenSSH/in-ssh ${WORKDIR}/in-ssh && \
    cp -r /profuzzbench/subjects/SSH/OpenSSH/ssh.dict ${WORKDIR}/ssh.dict && \
    cp -r /profuzzbench/subjects/SSH/OpenSSH/cov_script.sh ${WORKDIR}/cov_script && \
    cp -r /profuzzbench/subjects/SSH/OpenSSH/run.sh ${WORKDIR}/run


COPY --chown=ubuntu:ubuntu ./02-profuzzbench-libafl/preload/openssh/run.sh /run.sh

USER root
RUN chown -R ubuntu:ubuntu /libafl-fizzle-bench && \
    cp /preload_fuzzer/target/ld_preload_fuzz.so /ld_preload_fuzz.so && \
    chown -R ubuntu:ubuntu /home/ubuntu/experiments/in-ssh/ && \
    mkdir /out && chown -R ubuntu:ubuntu /out

USER ubuntu

CMD /bin/bash

