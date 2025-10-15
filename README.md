# 🔌⚡ Fizzle ⚡🔌 - Research Artifacts

Fizzle is a dynamically-linked shared library for emulating system library
functions in a deterministic manner to a *NIX application. It is designed to
be preloaded (either via `LD_PRELOAD` or `DYLD_INSERT_LIBRARIES`) to interpose
libc functions, and it comes with a configurable I/O plugin interface for
providing custom inputs to network sockets, nameserver lookups, files and the
like.

This artifact submission contains not only Fizzle, but also the adaption of
Fizzle, Nyx-Net's preload shim, and AFLNet's socket input mechanism to a
standardized LibAFL mutation engine. AFLNet and Nyx-Net represent the two
primary methods used to fuzz network servers--remote socket communication and
I/O preloading, respectively. Other network fuzzing research generally has
built off of one of these two input mechanisms. However, these various network
fuzzers all implement differing fuzzing scheduler/mutation backends. Since
Fizzle focuses solely on the challenges of input and halting detection, we
devised a standardized packet mutation backend to produce a level playing field
for the input mechanisms used by Fizzle, Nyx-Net and AFLNet.

In addition to these components, this artifact contains versions of AFLNet and
Nyx-Net that have been patched to a) emit standardized stability metrics and
b) enable the user to define a fixed starting seed to reproducibly run
the campaign from (functionality later introduced by AFL++).

Lastly, this artifact contains scripts and Docker definitions necessary to run
experiments that reproduce the claims made in our paper; these make use of the
above components.
