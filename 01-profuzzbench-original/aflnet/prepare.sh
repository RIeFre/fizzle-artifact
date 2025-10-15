#!/bin/bash

echo "Removing old profuzzbench directory..."
rm -r --interactive=never profuzzbench
if [ $? -ne 0 ]; then
    echo "No old directory to be removed."
fi

echo "Copying profuzzbench submodule to this directory..."
cp -r ../../profuzzbench ./
RV=$?
if [ $RV -ne 0 ]; then
    echo "[ERROR] prepare.sh failed: profuzzbench directory not found. If you haven't already, try using 'git submodule init --recursive' to initialize the submodule."
    exit $RV
fi

cd profuzzbench
rm -rf .git
git init -b tmp
cd ..

echo "Applying deterministic-dockerfiles.patch to profuzzbench..."
cd profuzzbench
git apply ../deterministic-dockerfiles.patch
RV=$?
if [ $RV -ne 0 ]; then
    echo "[ERROR] prepare.sh failed: failed to apply patch to one of the ProFuzzBench Dockerfiles."
    exit $RV
fi

cd ..

echo "Adding aflnet-deterministic.patch to each of the subjects:"
for target in DAAP/forked-daapd DICOM/Dcmtk DNS/Dnsmasq DTLS/TinyDTLS FTP/BFTPD FTP/LightFTP FTP/ProFTPD FTP/PureFTPD RTSP/Live555 SIP/Kamailio SMTP/Exim SSH/OpenSSH TLS/OpenSSL
do
echo "$target..."
cp aflnet-deterministic.patch profuzzbench/subjects/$target/
done

echo "Adding profuzzbench_build_aflnet.sh to the execution scripts subdirectory..."
cp profuzzbench_build_aflnet.sh profuzzbench/scripts/execution/
cp profuzzbench_exec_aflnet.sh profuzzbench/scripts/execution/
cp profuzzbench_exec_common_pin.sh profuzzbench/scripts/execution/

echo "Done."

