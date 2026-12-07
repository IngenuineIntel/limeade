# TODOs

## Fixes

 - [ ] Limeade Client hangs in a weird way when exiting from unrecoverable error
 - [X] LCE fails to captures forks
 - [X] LCE fails to capture ptraces
 - [ ] Make sure LCE cannot output partial data, that would be bad
 - [ ] Make sure Limeade Client cannot output partial data, that would be bad

## Features

 - [ ] More syscalls supported by LCE (vfork, clone, posix_spawn)
 - [ ] Detecting and truncating redundant logs (like unlinking over and over) (if possible)
 - [X] Settings for more granular control of probing behavior in LCE
 - [X] Better top-level Makefile
 - [X] Better repository arrangement as a whole

