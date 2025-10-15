#!/bin/bash

set -e

export DEBIAN_FRONTEND=noninteractive

read -r -p "NOTE: script will run non-interactively from here on to install necessary prerequisites (e.g., Docker). This script should only be run once on a system. Proceed? [y/N] " response
case "$response" in
    [yY][eE][sS]|[yY])
        echo "Continuing installation..."
        ;;
    *)
        echo "Response other than 'y'/'Y'/'yes' received--aborting script"
        exit 1
        ;;
esac

echo "Installing tmux and uidmap..."
apt update
apt install -y tmux uidmap
echo "tmux and uidmap installed."

echo "Installing Docker apt keyring..."
apt-get update
apt-get install ca-certificates curl
install -m 0755 -d /etc/apt/keyrings
curl -fsSL https://download.docker.com/linux/ubuntu/gpg -o /etc/apt/keyrings/docker.asc
chmod a+r /etc/apt/keyrings/docker.asc
echo "Docker apt keyring installed."

echo "Adding docker repository to apt sources..."
# Add the repository to apt sources:
echo \
  "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/ubuntu \
  $(. /etc/os-release && echo "${UBUNTU_CODENAME:-$VERSION_CODENAME}") stable" | \
  tee /etc/apt/sources.list.d/docker.list > /dev/null
apt-get update
echo "Docker apt repository added."

echo "Installing docker via apt..."
apt-get install -y docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
echo "Docker installed."

echo "Adding user to group 'docker'..."
usermod -aG docker $SUDO_USER
echo "Added user to 'docker' group."

echo "Installing python dependencies..."
apt update && apt install -y python3-matplotlib python3-numpy python3-pandas python3-tqdm python3-scipy
echo "Python dependencies installed."

echo "Calling ./prepare_environ.sh..."
./prepare_environ.sh
echo "./prepare_environ.sh returned without error."

echo "Installation of prerequisites complete!"
echo "Please exit this session and log back in so group settings are applied."

