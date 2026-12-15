# TODOs

## Fixes

 - [ ] Make sure Limeade Client is stable (with recent changes)
 - [X] Limeade Client hangs in a weird way when exiting from unrecoverable error
 - [X] LCE fails to captures forks
 - [X] LCE fails to capture ptraces
 - [ ] Make the Client PROC thread's array only allocated once by using iteration
 over doubly linked list to calculate the correct size beforehand
 - [ ] Make sure LCE cannot output partial data, that would be bad

## Features

 - [ ] Make Receiver read from INI file `/limeade/limeade-receiver.ini` for
 path to Limeade database
 - [X] Support for vfork syscall
 - [ ] Support for clone syscall
 - [ ] Support for posix_spawn syscall
 - [ ] Increased verbosity for already supported syscalls
 - [ ] Concise information from complex syscalls in LCE (execveat, read)
 - [ ] Make Receiver start a new database every so often to prevent huge files
 - [X] Settings for more granular control of probing behavior in LCE
 - [X] Better top-level Makefile
 - [X] Better repository arrangement as a whole
 - [X] Make Receiver output Zlib standard compressed data

## >v0.1

 - [ ] Make LCE create a second procfile for data on when entries are dropped
 - [ ] Make Client read this second procfile occasionally and log warning when
 entries have been dropped
 - [ ] Make sure Limeade Client cannot output partial data, that would be bad
 - [ ] Make LCE read configurations from `/limeade/lce.ini` instead of via a header
 - [ ] As impeccable of performance as possible
 - [ ] On-release packaging CI

