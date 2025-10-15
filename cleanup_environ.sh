#!/bin/bash

# Note: this script should be run as root in the server you have run experiments
# on once you have finished for security reasons.
#
# Disabling ASLR for prolonged stretches is not advised, as it reduces the
# resilience of your system against potential memory corruption exploits.
#
# Likewise, it is advised that the core_pattern be reset so that core dumps of
# programs containing potentially sensitive information are not accidentally
# written in overly permissive directories.

OLD_ULIMIT=$(cat .old_ulimit_c)
ulimit -c $OLD_ULIMIT
rm .old_ulimit_c

cat .old_randomize_va_space >  /proc/sys/kernel/randomize_va_space
rm .old_randomize_va_space

cat .old_core_pattern > /proc/sys/kernel/core_pattern
rm .old_core_pattern

cat .old_scaling_governor | tee /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor
rm .old_scaling_governor

