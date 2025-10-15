FROM libafl-base

# Use ubuntu as default username
USER ubuntu
WORKDIR /home/ubuntu

# Import environment variable to pass as parameter to make (e.g., to make parallel builds with -j)
ARG MAKE_OPT

# # Set up environment variables for AFLNet
ENV WORKDIR="/home/ubuntu/experiments" \
    AFLNET="/home/ubuntu/aflnet" \
    PATH="${PATH}:${AFLNET}:/home/ubuntu/.local/bin:${WORKDIR}" \
    AFL_PATH="${AFLNET}"

RUN mkdir $WORKDIR && \
    cp /profuzzbench/subjects/FTP/BFTPD/fuzzing.patch ${WORKDIR}/fuzzing.patch \
    && cp /profuzzbench/subjects/FTP/BFTPD/gcov.patch ${WORKDIR}/gcov.patch

# Set up Bftpd for fuzzing
RUN cd ${WORKDIR} && \
    wget https://sourceforge.net/projects/bftpd/files/bftpd/bftpd-5.7/bftpd-5.7.tar.gz && \
    tar -zxvf bftpd-5.7.tar.gz && \
    cd bftpd && \
    patch -p1 < ${WORKDIR}/fuzzing.patch && \
    sed -i 's/CFLAGS=/CFLAGS+=/g' Makefile && \
    sed -i 's/<config.h>/"config.h"/g' *.c *.h && \
    sed -i 's/<main.h>/"main.h"/g' *.c *.h && \
    sed -i 's/<mystring.h>/"mystring.h"/g' *.c *.h && \
    sed -i 's/VERSION/"5.7"/g' *.c *.h && \
    CC=afl-clang-fast CFLAGS=-fcommon make clean all $MAKE_OPT
    # AFL_USE_ASAN=1 CC=afl-clang-fast make clean all $MAKE_OPT

# Set up Bftpd for coverage analysis
RUN cd ${WORKDIR} && \
    mkdir ${WORKDIR}/bftpd-gcov && \
    tar -zxvf bftpd-5.7.tar.gz -C ${WORKDIR}/bftpd-gcov --strip-components=1 && \
    cd ${WORKDIR}/bftpd-gcov && \
    patch -p1 < ${WORKDIR}/gcov.patch && \
    sed -i 's/CFLAGS=/CFLAGS+=/g' Makefile && \
    sed -i 's/<config.h>/"config.h"/g' *.c *.h && \
    sed -i 's/<main.h>/"main.h"/g' *.c *.h && \
    sed -i 's/<mystring.h>/"mystring.h"/g' *.c *.h && \
    sed -i 's/VERSION/"5.7"/g' *.c *.h && \
    make CFLAGS=-fcommon $MAKE_OPT

RUN cp /profuzzbench/subjects/FTP/BFTPD/basic.conf ${WORKDIR}/basic.conf \
    && cp -r /profuzzbench/subjects/FTP/BFTPD/in-ftp ${WORKDIR}/in-ftp \
    && cp /profuzzbench/subjects/FTP/BFTPD/ftp.dict ${WORKDIR}/ftp.dict \
    && cp /profuzzbench/subjects/FTP/BFTPD/run.sh ${WORKDIR}/run \
    && cp /profuzzbench/subjects/FTP/BFTPD/clean.sh ${WORKDIR}/clean \
    && cp /profuzzbench/subjects/FTP/BFTPD/cov_script.sh ${WORKDIR}/cov_script

RUN mkdir /home/ubuntu/ftpshare && \
    chown -R ubuntu:ubuntu /home/ubuntu/ftpshare

# Switch default user to root
USER root
COPY ./02-profuzzbench-libafl/aflnet/bftpd/run.sh /run.sh

RUN echo "ubuntu:ubuntu" | chpasswd

