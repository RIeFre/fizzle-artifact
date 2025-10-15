FROM ubuntu:24.04

ENV LLVM_VERSION=17 \
    GCC_VERSION=13 \
    DEBIAN_FRONTEND=noninteractive \
    TZ=Europe/Paris

# AFLPlusPlus dependencies
RUN apt-get update && \
    apt-get install -y \
    curl \
    ninja-build \
    python3-dev \
    libglib2.0-dev \
    libpixman-1-dev \
    python3-setuptools \
    libgtk-3-dev \
    cmake \
    make \
    git \
    lld-$LLVM_VERSION \
    llvm-$LLVM_VERSION \
    llvm-$LLVM_VERSION-dev \
    clang-$LLVM_VERSION \
    gcc \
    g++ \
    sudo \
    apt-utils \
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
    libpcap-dev \
    wget && \
    apt-get install -y \
    gcc-$(gcc --version|head -n1|sed 's/\..*//'|sed 's/.* //')-plugin-dev \
    libstdc++-$(gcc --version|head -n1|sed 's/\..*//'|sed 's/.* //')-dev

RUN cd / && \
    git clone https://github.com/profuzzbench/profuzzbench && \
    cd profuzzbench && \
    git checkout 8573ec81d68f2c1ffc8f5e605dfdd9c61fbeb074 && \
    chmod 777 /tmp && \
    cd / && \
    git clone https://github.com/AFLplusplus/AFLplusplus && \
    cd AFLplusplus && \
    git checkout v4.30c && \
    make all && \
    make install

WORKDIR /home/ubuntu
ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y \
    && chmod -R a+w $RUSTUP_HOME $CARGO_HOME
RUN rustup default nightly

COPY ./fizzle /fizzle

COPY ./libafl-fizzle-bench /libafl-fizzle-bench
COPY ./netfuzzbench-common /netfuzzbench-common
COPY --chown=ubuntu:ubuntu libafl-aflcalibration /libafl-aflcalibration
COPY ./libafl-aflnet /libafl-aflnet
COPY ./libafl-aflnet-bench /libafl-aflnet-bench
RUN cd /libafl-fizzle-bench && cargo build --release && \
    cd /libafl-aflnet-bench && cargo build --release

COPY ./preload_fuzzer /preload_fuzzer
RUN cd /preload_fuzzer && \
    ./compile_64.sh && \
    cp target/ld_preload_fuzz.so /ld_preload_fuzz.so

