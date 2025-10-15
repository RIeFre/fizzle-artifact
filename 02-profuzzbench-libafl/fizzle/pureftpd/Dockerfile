FROM libafl-base

USER ubuntu
WORKDIR /home/ubuntu

# Set up environment variables for AFLNet
ENV WORKDIR="/home/ubuntu/experiments"

RUN mkdir $WORKDIR && \
    cp /profuzzbench/subjects/FTP/PureFTPD/fuzzing.patch ${WORKDIR}/fuzzing.patch && \
    cp /profuzzbench/subjects/FTP/PureFTPD/gcov.patch ${WORKDIR}/gcov.patch

# Set up PureFTPD for fuzzing
RUN cd ${WORKDIR} && \
    git clone https://github.com/jedisct1/pure-ftpd.git && \
    cd pure-ftpd && \
    git checkout c21b45f && \
    patch -p1 < ${WORKDIR}/fuzzing.patch && \
    ./autogen.sh && \
    CC="afl-clang-fast" CXX="afl-clang-fast++" ./configure --without-privsep -without-capabilities && \
    make $MAKE_OPT

# Set up PureFTPD for coverage analysis
RUN cd ${WORKDIR} && \
    git clone https://github.com/jedisct1/pure-ftpd.git pure-ftpd-gcov && \
    cd pure-ftpd-gcov && \
    git checkout c21b45f && \
    patch -p1 < ${WORKDIR}/gcov.patch && \
    ./autogen.sh && \
    CFLAGS="-fprofile-arcs -ftest-coverage" CPPFLAGS="-fprofile-arcs -ftest-coverage" CXXFLAGS="-fprofile-arcs -ftest-coverage" LDFLAGS="-fprofile-arcs -ftest-coverage" ./configure --without-privsep -without-capabilities && \
    make $MAKE_OPT

RUN cp -r /profuzzbench/subjects/FTP/PureFTPD/in-ftp ${WORKDIR}/in-ftp && \
    cp /profuzzbench/subjects/FTP/PureFTPD/ftp.dict ${WORKDIR}/ftp.dict && \
    cp /profuzzbench/subjects/FTP/PureFTPD/run.sh ${WORKDIR}/run && \
    cp /profuzzbench/subjects/FTP/PureFTPD/clean.sh ${WORKDIR}/clean && \
    cp /profuzzbench/subjects/FTP/PureFTPD/cov_script.sh ${WORKDIR}/cov_script 

# Switch default user to root
USER root
WORKDIR /home/ubuntu

COPY ./02-profuzzbench-libafl/fizzle/pureftpd/Fizzle.toml /fizzle/fizzle/Fizzle.toml
RUN cd /fizzle && cargo build --release

COPY ./02-profuzzbench-libafl/fizzle/pureftpd/run.sh /run.sh

RUN useradd -g users -m fuzzing && \
    echo "fuzzing:fuzzing" | chpasswd

