FROM libafl-base

WORKDIR /home/ubuntu

# Set up environment variables for AFLNet
ENV WORKDIR="/home/ubuntu/experiments" \
    AFL_NO_AFFINITY=1

RUN mkdir $WORKDIR && \
    cp /profuzzbench/subjects/DNS/Dnsmasq/dnsmasq.patch ${WORKDIR}/dnsmasq.patch

# Download and compile Dnsmasq for fuzzing
RUN cd $WORKDIR && \
    git clone git://thekelleys.org.uk/dnsmasq.git && \
    cd dnsmasq && \
    git checkout v2.73rc6 && \
    patch -p1 < ${WORKDIR}/dnsmasq.patch && \
#    AFL_USE_ASAN=1 CC=afl-clang-fast make $MAKE_OPT
    CC=afl-clang-fast make $MAKE_OPT

# Download and compile Dnsmasq for coverage analysis
RUN cd $WORKDIR && \
    git clone git://thekelleys.org.uk/dnsmasq.git dnsmasq-gcov && \
    cd dnsmasq-gcov && \
    git checkout v2.73rc6 && \
    patch -p1 < ${WORKDIR}/dnsmasq.patch && \
    make CFLAGS="-fprofile-arcs -ftest-coverage" LDFLAGS="-fprofile-arcs -ftest-coverage" $MAKE_OPT

RUN cp -r /profuzzbench/subjects/DNS/Dnsmasq/in-dns ${WORKDIR}/in-dns && \
    cp /profuzzbench/subjects/DNS/Dnsmasq/dns.dict ${WORKDIR}/dns.dict && \
    cp /profuzzbench/subjects/DNS/Dnsmasq/cov_script.sh ${WORKDIR}/cov_script && \
    cp /profuzzbench/subjects/DNS/Dnsmasq/run.sh ${WORKDIR}/run && \
    cp /profuzzbench/subjects/DNS/Dnsmasq/dnsmasq.conf ${WORKDIR}/dnsmasq.conf

RUN cp ${WORKDIR}/dnsmasq.conf /etc/ && \
    echo address=/test.com/5.5.5.5 | tee -a /etc/dnsmasq.conf

COPY ./02-profuzzbench-libafl/fizzle/dnsmasq/dns_queries.raw /home/ubuntu/experiments/in-dns/
COPY ./02-profuzzbench-libafl/fizzle/dnsmasq/Fizzle.toml /fizzle/fizzle/Fizzle.toml
RUN cd /fizzle && cargo build --release

COPY ./02-profuzzbench-libafl/fizzle/dnsmasq/run.sh /run.sh

