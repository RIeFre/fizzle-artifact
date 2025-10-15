FROM libafl-base

WORKDIR /home/ubuntu

# Set up environment variables for AFLNet
ENV WORKDIR="/home/ubuntu/experiments"

RUN mkdir $WORKDIR

RUN apt-get update && \
    apt-get -y install \
    psmisc \
    libpcre3-dev \
    pkg-config \
    libdb-dev \
    libgdbm-dev \
    build-essential \
    openssl \
    clang \
    graphviz-dev \
    git \
    autoconf \
    libgnutls28-dev \
    libssl-dev \
    llvm \
    python3-pip \
    nano \
    net-tools \
    vim \
    gdb \
    strace \
    wget \
    apt-utils \
    libnsl2 \
    libnsl-dev

RUN cp /profuzzbench/subjects/SMTP/Exim/exim.patch ${WORKDIR}/exim.patch \
    && cp /profuzzbench/subjects/SMTP/Exim/exim-rand.patch ${WORKDIR}/exim-rand.patch \
    && cp /profuzzbench/subjects/SMTP/Exim/exim-log-bug.patch ${WORKDIR}/exim-log-bug.patch \
    && cp /profuzzbench/subjects/SMTP/Exim/exim.configure.patch ${WORKDIR}/exim.configure.patch 

# Download, compile and install Exim for fuzzing
RUN cd ${WORKDIR} && \
    git clone https://github.com/Exim/exim && \
    cd exim && \
    git checkout 38903fb && \
    patch -p1 < ${WORKDIR}/exim-rand.patch && \
    patch -p1 < ${WORKDIR}/exim-log-bug.patch && \
    cd src; mkdir Local; cp src/EDITME Local/Makefile && \
    cd Local; patch -p1 < ${WORKDIR}/exim.patch; cd .. && \
    make CC=afl-clang-fast clean all install $MAKE_OPT

# Download and compile Exim for coverage analysis
RUN cd ${WORKDIR} && \
    git clone https://github.com/Exim/exim exim-gcov && \
    cd exim-gcov && \
    git checkout 38903fb && \
    patch -p1 < ${WORKDIR}/exim-rand.patch && \
    patch -p1 < ${WORKDIR}/exim-log-bug.patch && \
    cd src; mkdir Local; cp src/EDITME Local/Makefile && \
    cd Local; patch -p1 < ${WORKDIR}/exim.patch; cd .. && \
    make CFLAGS="-fprofile-arcs -ftest-coverage" LDFLAGS="-fprofile-arcs -ftest-coverage" LFLAGS+="-lgcov --coverage" clean all $MAKE_OPT

# Configure exim
RUN cd /usr/exim && \
    patch -p1 < ${WORKDIR}/exim.configure.patch && \
    chmod 1777 /var/mail

ENV PATH="/usr/exim/bin:${PATH}"

RUN cp -r /profuzzbench/subjects/SMTP/Exim/in-smtp ${WORKDIR}/in-smtp \
    && cp /profuzzbench/subjects/SMTP/Exim/smtp.dict ${WORKDIR}/smtp.dict \
    && cp /profuzzbench/subjects/SMTP/Exim/cov_script.sh ${WORKDIR}/cov_script \
    && cp /profuzzbench/subjects/SMTP/Exim/run.sh ${WORKDIR}/run \
    && cp /profuzzbench/subjects/SMTP/Exim/clean.sh ${WORKDIR}/clean

USER root

COPY ./02-profuzzbench-libafl/fizzle/exim/Fizzle.toml /fizzle/fizzle/Fizzle.toml
RUN cd /fizzle && \
    sed -i 's/pub const FIZZLE_HEAP_SIZE: usize = 30 * 1024/pub const FIZZLE_HEAP_SIZE: usize = 256/g' /fizzle/fizzle/src/constants.rs && \
    cargo build --release

COPY ./02-profuzzbench-libafl/fizzle/exim/run.sh /run.sh

