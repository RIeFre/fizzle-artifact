FROM libafl-base

USER ubuntu
WORKDIR /home/ubuntu

RUN git clone https://github.com/profuzzbench/aflnet.git

# # Set up environment variables for AFLNet
ENV WORKDIR="/home/ubuntu/experiments"
ENV AFLNET="/home/ubuntu/aflnet"

RUN mkdir $WORKDIR

RUN cp /profuzzbench/subjects/FTP/LightFTP/fuzzing.patch ${WORKDIR}/fuzzing.patch && \
    cp /profuzzbench/subjects/FTP/LightFTP/gcov.patch ${WORKDIR}/gcov.patch

# Download and compile LightFTP for fuzzing
RUN cd $WORKDIR && \
    git clone https://github.com/hfiref0x/LightFTP.git && \
    cd LightFTP && \
    git checkout 5980ea1 && \
    patch -p1 < ${WORKDIR}/fuzzing.patch && \
    cd Source/Release && \
    CC=afl-clang-fast make clean all $MAKE_OPT
    # AFL_USE_ASAN=1 CC=afl-clang-fast make clean all $MAKE_OPT

# Set up LightFTP for fuzzing
RUN cd ${WORKDIR}/LightFTP/Source/Release && \
    cp ${AFLNET}/tutorials/lightftp/fftp.conf ./ && \
    cp ${AFLNET}/tutorials/lightftp/ftpclean.sh ./ && \
    cp -r ${AFLNET}/tutorials/lightftp/certificate /home/ubuntu && \
    mkdir /home/ubuntu/ftpshare

# Download and compile LightFTP for coverage analysis
RUN cd $WORKDIR && \
    git clone https://github.com/hfiref0x/LightFTP.git LightFTP-gcov && \
    cd LightFTP-gcov && \
    git checkout 5980ea1 && \
    patch -p1 < ${WORKDIR}/gcov.patch && \
    cd Source/Release && \
    make CFLAGS="-fprofile-arcs -ftest-coverage" CPPFLAGS="-fprofile-arcs -ftest-coverage" CXXFLAGS="-fprofile-arcs -ftest-coverage" LDFLAGS="-fprofile-arcs -ftest-coverage" clean all $MAKE_OPT

# Set up LightFTP for fuzzing
RUN cd ${WORKDIR}/LightFTP-gcov/Source/Release && \
    cp ${AFLNET}/tutorials/lightftp/fftp.conf ./ && \
    cp ${AFLNET}/tutorials/lightftp/ftpclean.sh ./


RUN cp /profuzzbench/subjects/FTP/LightFTP/ftp.dict ${WORKDIR}/ftp.dict && \
    cp -r /profuzzbench/subjects/FTP/LightFTP/in-ftp ${WORKDIR}/in-ftp && \
    cp /profuzzbench/subjects/FTP/LightFTP/run.sh ${WORKDIR}/run && \
    cp /profuzzbench/subjects/FTP/LightFTP/clean.sh ${WORKDIR}/ftpclean && \
    cp /profuzzbench/subjects/FTP/LightFTP/cov_script.sh ${WORKDIR}/cov_script

USER root

RUN set -i 's/rm ~/rm -f ~/g' ${WORKDIR}/ftpclean && \
    sed -i 's/~/\/home\/ubuntu/g' ${WORKDIR}/ftpclean && \
    echo "ubuntu:ubuntu" | chpasswd

COPY ./02-profuzzbench-libafl/aflnet/lightftp/run.sh /run.sh

