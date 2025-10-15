#!/bin/bash

# Note: this script should be run as root in the server you intend to run experiments on

echo $(ulimit -c) > .old_ulimit_c
ulimit -c unlimited

cat /proc/sys/kernel/randomize_va_space > .old_randomize_va_space
echo 0 >  /proc/sys/kernel/randomize_va_space

cat /proc/sys/kernel/core_pattern > .old_core_pattern
echo 'core' > /proc/sys/kernel/core_pattern

cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor > .old_scaling_governor
echo performance | tee /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor

