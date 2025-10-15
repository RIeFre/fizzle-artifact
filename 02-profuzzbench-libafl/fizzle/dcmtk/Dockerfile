FROM libafl-base

# Use ubuntu as default username
USER ubuntu
WORKDIR /home/ubuntu

# Import environment variable to pass as parameter to make (e.g., to make parallel builds with -j)
ARG MAKE_OPT

# Set up environment variables for AFLNet
ENV WORKDIR="/home/ubuntu/experiments"

RUN mkdir $WORKDIR

RUN cp /profuzzbench/subjects/DICOM/Dcmtk/fuzzing.patch ${WORKDIR}/fuzzing.patch \
    && cp /profuzzbench/subjects/DICOM/Dcmtk/normal.patch ${WORKDIR}/normal.patch \
    && cp /profuzzbench/subjects/DICOM/Dcmtk/dcmqrscp.cfg ${WORKDIR}/dcmqrscp.cfg \
    && cp -r /profuzzbench/subjects/DICOM/Dcmtk/in-dicom ${WORKDIR}/in-dicom \
    && cp /profuzzbench/subjects/DICOM/Dcmtk/cov_script.sh ${WORKDIR}/cov_script \
    && cp /profuzzbench/subjects/DICOM/Dcmtk/dicom.dic ${WORKDIR}/dicom.dic

USER root

# Set up environment variables for ASAN
# env ASAN_OPTIONS='abort_on_error=1:symbolize=0:detect_leaks=0:detect_stack_use_after_return=1:detect_container_overflow=0:poison_array_cookie=0:malloc_fill_byte=0:max_malloc_fill_size=16777216'

# Download and compile Dcmtk for fuzzing
RUN cd $WORKDIR && \
    git clone https://github.com/DCMTK/dcmtk && \
    cd dcmtk && \
    git checkout 7f8564c && \
    patch -p1 < $WORKDIR/fuzzing.patch && \
    mkdir build && cd build && \
    cmake .. && \
    #AFL_USE_ASAN=1 make dcmqrscp $MAKE_OPT
    make dcmqrscp $MAKE_OPT

# Download and compile Dcmtk for coverage analysis
RUN cd $WORKDIR && \
    git clone https://github.com/DCMTK/dcmtk dcmtk-gcov && \
    cd dcmtk-gcov && \
    git checkout 7f8564c && \
    patch -p1 < $WORKDIR/normal.patch && \
    mkdir build && cd build && \
    cmake -G"Unix Makefiles" .. -DCMAKE_C_FLAGS="-g -fprofile-arcs -ftest-coverage" -DCMAKE_CXX_FLAGS="-g -fprofile-arcs -ftest-coverage" && \
    make dcmqrscp $MAKE_OPT

ENV DCMDICTPATH=${WORKDIR}/dcmtk/dcmdata/data/dicom.dic

RUN cd $WORKDIR/dcmtk/build/bin && \
    mkdir ACME_STORE && \
    cp $WORKDIR/dcmqrscp.cfg ./

RUN cd $WORKDIR/dcmtk-gcov/build/bin && \
    mkdir ACME_STORE && \
    cp $WORKDIR/dcmqrscp.cfg ./

COPY ./02-profuzzbench-libafl/fizzle/dcmtk/Fizzle.toml /fizzle/fizzle/Fizzle.toml
RUN cd /fizzle && cargo build --release

COPY ./02-profuzzbench-libafl/fizzle/dcmtk/run.sh /run.sh
