# TODOs

## Fixes

 - [X] Limeade Client hangs in a weird way when exiting from unrecoverable error
 - [X] LCE fails to captures forks
 - [X] LCE fails to capture ptraces
 - [ ] Make sure LCE cannot output partial data, that would be bad
 - [ ] Make sure Limeade Client cannot output partial data, that would be bad

## Features

 - [X] Support for vfork syscall
 - [ ] Support for clone syscall
 - [ ] Support for posix_spawn syscall
 - [ ] Increased verbosity for already supported syscalls
 - [ ] Concise information from complex syscalls in LCE (execveat, read)
 - [X] Settings for more granular control of probing behavior in LCE
 - [X] Better top-level Makefile
 - [X] Better repository arrangement as a whole
 - [X] Make Receiver output Zlib standard compressed data

## >v0.1

 - [ ] Make LCE read configurations from `/limeade/lce.ini` instead of via a header (maybe in v0.2)
 - [ ] As impeccable of performance as possible
 - [ ] On-release packaging CI
