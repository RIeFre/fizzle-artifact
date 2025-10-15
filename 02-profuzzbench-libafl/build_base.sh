#!/bin/bash

set -e

docker build -f ./Dockerfile -t libafl-base ../

