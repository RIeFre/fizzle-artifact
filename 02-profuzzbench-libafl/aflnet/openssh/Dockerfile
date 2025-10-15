FROM libafl-base

# Use ubuntu as default username
USER ubuntu
WORKDIR /home/ubuntu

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
    patch -p1 < ${WORKDIR}/rand.patch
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

# Download and compile OpenSSH for coverage analysis
RUN cd ${WORKDIR} && \
    git clone https://github.com/vegard/openssh-portable.git openssh-gcov && \
    cd openssh-gcov && \
    git checkout 7cfea58 && \
    cp ${WORKDIR}/rand.inc . && \
    patch -p1 < ${WORKDIR}/rand.patch && \
    autoreconf && \
    ./configure  --without-zlib-version-check \
    CC="gcc" \
    CFLAGS="-g -O3 -fprofile-arcs -ftest-coverage -I$WORKDIR/openssl-install/include" \
    LDFLAGS="-fprofile-arcs -ftest-coverage" \
    --with-openssl=$WORKDIR/openssl-install \
    --with-ldflags="-L$WORKDIR/openssl-install/lib" \
    --prefix=$PWD/install \
    --with-privsep-path=$PWD/var-empty \
    --with-sandbox=no \
    --with-privsep-user=ubuntu && \
    make $MAKE_OPT && \
    make install

RUN cp -r /profuzzbench/subjects/SSH/OpenSSH/in-ssh ${WORKDIR}/in-ssh && \
    cp -r /profuzzbench/subjects/SSH/OpenSSH/ssh.dict ${WORKDIR}/ssh.dict && \
    cp -r /profuzzbench/subjects/SSH/OpenSSH/cov_script.sh ${WORKDIR}/cov_script && \
    cp -r /profuzzbench/subjects/SSH/OpenSSH/run.sh ${WORKDIR}/run

USER root
COPY --chown=ubuntu:ubuntu ./02-profuzzbench-libafl/aflnet/openssh/run.sh /run.sh

RUN mkdir /out && chown -R ubuntu:ubuntu /out && chown -R ubuntu:ubuntu /libafl-aflnet-bench
USER ubuntu

CMD /bin/bash
