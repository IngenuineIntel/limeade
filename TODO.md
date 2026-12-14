# TODOs

## Fixes

 - [X] Limeade Client hangs in a weird way when exiting from unrecoverable error
 - [X] LCE fails to captures forks
 - [X] LCE fails to capture ptraces
 - [ ] Make sure LCE cannot output partial data, that would be bad
 - [ ] Make sure Limeade Client cannot output partial data, that would be bad

## Features

 - [ ] More syscalls supported by LCE (vfork, clone, posix_spawn)
 - [ ] Concise information from complex syscalls in LCE (execveat, read)
 - [X] Settings for more granular control of probing behavior in LCE
 - [X] Better top-level Makefile
 - [X] Better repository arrangement as a whole
 - [X] Make Receiver output Zlib standard compressed data

