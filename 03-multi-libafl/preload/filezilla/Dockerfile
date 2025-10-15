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
    cargo \
    libgtk-3-dev \
    cmake \
    make \
    git \
    lld-$LLVM_VERSION \
    llvm-$LLVM_VERSION \
    llvm-$LLVM_VERSION-dev \
    clang-$LLVM_VERSION \
    gcc \
    g++ && \
    # Necessary for the `gcc` commands to be evaluated
    apt-get install -y \
    gcc-$(gcc --version|head -n1|sed 's/\..*//'|sed 's/.* //')-plugin-dev \
    libstdc++-$(gcc --version|head -n1|sed 's/\..*//'|sed 's/.* //')-dev
RUN git clone https://github.com/AFLplusplus/AFLplusplus && \
    cd AFLplusplus && \
    git checkout v4.30c && \
    make distrib && \
    make install
# Install common dependencies
RUN apt-get -y update && \
    apt-get -y install sudo \
    build-essential \
    git \
    pkg-config \
    libicu-dev \
    bison  \
    flex \
    libreadline-dev \
    zlib1g-dev \
    openssl \
    clang \
    graphviz-dev \
    git \
    autoconf \
    libgnutls28-dev \
    llvm \
    python3-pip \
    nano \
    net-tools \
    vim \
    gdb \
    strace \
    wget 
# Add a new user ubuntu, pass: ubuntu
RUN groupadd main && \
    useradd -rm -d /home/main -s /bin/bash -g main -G sudo -u 1001 main -p "$(openssl passwd -1 main)" && \
    usermod -aG sudo main
RUN chmod 777 /tmp
#RUN apt install python-gcovr=4.2
#RUN pip3 install gcovr==4.2
# Use ubuntu as default username
USER main
WORKDIR /home/main
# Import environment variable to pass as parameter to make (e.g., to make paral>
ARG MAKE_OPT
# Set up environment variables for AFLNet
ENV WORKDIR="/home/main/experiments"
ENV AFLNET="/AFLplusplus"
ENV PATH="${PATH}:${AFLNET}:/home/ubuntu/.local/bin:${WORKDIR}"
ENV AFL_PATH="${AFLNET}"
ENV AFL_LLVM_NOT_ZERO=1
RUN mkdir $WORKDIR
USER root
# Download and compile OpenSSL 1.0.2
# (for compatibility with older OpenSSH used in this benchmark)
RUN cd ${WORKDIR} && \
    git clone https://github.com/openssl/openssl openssl && \
    cd openssl && \
    git checkout 12ad22d && \
#    ./Configure linux-x86_64-clang shared --prefix=$WORKDIR/openssl-install && \
    ./Configure linux-x86_64-clang shared && \
    make $MAKE_OPT && \
    make install
#ENV LD_LIBRARY_PATH="${WORKDIR}/openssl-install/lib"
#Download Dependencies for Filezilla
RUN apt-get update && apt-get -y install gnutls-dev libdbus-1-dev autoconf automake subversion libtool
#RUN cd ${WORKDIR} && \
#    git clone https://github.com/wxWidgets/wxWidgets.git && \
#    cd wxWidgets && \
#    git checkout 721d62a && \
#    mkdir buildgtk && \
#    cd buildgtk && \
#    ../configure --with-gtk && \
#    make $MAKE_OPT && \
#    make install && \
#    ldconfig 
RUN apt-get update && apt-get -y install xdg-utils libsqlite3-dev gettext libgettextpo-dev libboost-all-dev

# Temporary workaround for svn not correctly pulling filezilla
COPY ./libfilezilla $WORKDIR/libfilezilla

RUN cd $WORKDIR && \
#    svn co -r 11195 https://svn.filezilla-project.org/svn/libfilezilla/trunk libfilezilla && \
    cd libfilezilla && \
    autoreconf -i && \
    ./configure && \
    make $MAKE_OPT && \
    make install   
RUN apt-get update && apt-get -y install libwxgtk3.2-dev 
# Download and compile forked-daapd for fuzzing
RUN cd $WORKDIR && \
    git clone https://github.com/nathaniel-bennett/filezilla-server-mirror.git filezilla-server && \
    cd filezilla-server && \
    autoreconf -i && \
    CC=$AFLNET/afl-clang-fast CXX=$AFLNET/afl-clang-fast++ ./configure --prefix=$PWD/install --with-pugixml=builtin
RUN cd $WORKDIR && \
    cd filezilla-server && \ 
    AFL_LLVM_NOT_ZERO=1 make $MAKE_OPT ; \
    make install
#The script needs to launch dbus and avahi-daemon using sudo
RUN echo "ALL ALL=(ALL) NOPASSWD: ALL" >> /etc/sudoers


### FIZZLE ###

# Install rust nightly builds
USER root
RUN apt-get -y update && apt-get install -y curl libpcap-dev && apt remove --purge -y cargo && apt -y autoremove && \
    chown -R ubuntu:ubuntu /home/main
USER ubuntu
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
ENV RUSTUP_HOME=/home/ubuntu/.cargo/rustup \
    CARGO_HOME=/home/ubuntu/.cargo/cargo \
    PATH=/home/ubuntu/.cargo/bin:$PATH
RUN rustup default nightly

COPY --chown=ubuntu:ubuntu netfuzzbench-common /netfuzzbench-common
COPY --chown=ubuntu:ubuntu libafl-aflcalibration /libafl-aflcalibration
COPY --chown=ubuntu:ubuntu libafl-fizzle-bench /libafl-fizzle-bench
COPY --chown=ubuntu:ubuntu fizzle /fizzle
COPY --chown=ubuntu:ubuntu 03-multi-libafl/preload/filezilla/Fizzle.toml /fizzle/fizzle/Fizzle.toml

RUN cd /libafl-fizzle-bench && cargo build --release 
RUN cd /fizzle && cargo build --release

COPY --chown=ubuntu:ubuntu 03-multi-libafl/preload/filezilla/run.sh /run.sh

USER root
RUN mkdir /out && chown -R ubuntu:ubuntu /out && \
    mkdir /home/ubuntu/mount && chown -R ubuntu:ubuntu /home/ubuntu/mount && \
    echo "ubuntu:ubuntu" | chpasswd

COPY ./preload_fuzzer /preload_fuzzer
RUN cd /preload_fuzzer && \
    ./compile_64.sh && \
    cp target/ld_preload_fuzz.so /ld_preload_fuzz.so && \
    chown ubuntu:ubuntu /ld_preload_fuzz.so

USER ubuntu
COPY --chown=ubuntu:ubuntu 03-multi-libafl/preload/filezilla/in-ftp /in-ftp
RUN mkdir /home/ubuntu/.config/
RUN mkdir /home/ubuntu/.config/filezilla-server/
COPY --chown=ubuntu:ubuntu 03-multi-libafl/preload/filezilla/settings.xml /home/ubuntu/.config/filezilla-server/
COPY --chown=ubuntu:ubuntu 03-multi-libafl/preload/filezilla/users.xml /home/ubuntu/.config/filezilla-server/
COPY --chown=ubuntu:ubuntu 03-multi-libafl/preload/filezilla/groups.xml /home/ubuntu/.config/filezilla-server/

CMD /bin/bash
