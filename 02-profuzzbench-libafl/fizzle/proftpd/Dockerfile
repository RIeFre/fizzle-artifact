FROM libafl-base

USER ubuntu
WORKDIR /home/ubuntu

ENV WORKDIR="/home/ubuntu/experiments"

RUN mkdir $WORKDIR

# Set up ProFTPD for fuzzing
RUN cd ${WORKDIR} && \
    git clone https://github.com/proftpd/proftpd.git && \
    cd proftpd && \
    git checkout 4017eff8 && \
    CC="afl-clang-fast" CXX="afl-clang-fast++" ./configure --enable-devel=nodaemon:nofork && \
    make $MAKE_OPT

# Set up ProFTPD for coverage analysis
RUN cd ${WORKDIR} && \
    git clone https://github.com/proftpd/proftpd.git proftpd-gcov && \
    cd proftpd-gcov && \
    git checkout 4017eff8 && \
    CFLAGS="-fprofile-arcs -ftest-coverage" CPPFLAGS="-fprofile-arcs -ftest-coverage" CXXFLAGS="-fprofile-arcs -ftest-coverage" LDFLAGS="-fprofile-arcs -ftest-coverage" ./configure --enable-devel=nodaemon:nofork && \
    make $MAKE_OPT

RUN cp /profuzzbench/subjects/FTP/ProFTPD/basic.conf ${WORKDIR}/basic.conf && \
    cp -r /profuzzbench/subjects/FTP/ProFTPD/in-ftp ${WORKDIR}/in-ftp && \
    cp /profuzzbench/subjects/FTP/ProFTPD/ftp.dict ${WORKDIR}/ftp.dict && \
    cp /profuzzbench/subjects/FTP/ProFTPD/run.sh ${WORKDIR}/run && \
    cp /profuzzbench/subjects/FTP/ProFTPD/clean.sh ${WORKDIR}/clean && \
    cp /profuzzbench/subjects/FTP/ProFTPD/cov_script.sh ${WORKDIR}/cov_script

RUN mkdir /home/ubuntu/ftpshare && \
    chown -R ubuntu:ubuntu /home/ubuntu/ftpshare

# Switch default user to root
USER root
WORKDIR /home/ubuntu

COPY ./02-profuzzbench-libafl/fizzle/proftpd/Fizzle.toml /fizzle/fizzle/Fizzle.toml
RUN cd /fizzle && cargo build --release

COPY ./02-profuzzbench-libafl/fizzle/proftpd/run.sh /run.sh

