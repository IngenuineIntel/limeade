# Limeade

<!-- TODO put some badges here so it looks cool :) -->

Limeade is a system for storing and analyzing network-wide system
telemetry. The data Limeade acquires, such as system call logs and
process data, may be useful for security reasearch, hueristic
detection, or forensic investigation. Limeade can run on clients
seamlessly and completely without notable performance incursion,
running on less than 20 megabytes and a hundredth of a single CPU
core.

> [!NOTE]
Limeade is very new, and still undergoing development. Bugs are
copious, and I am working hard to fix them as I attempt to reach a
stable release of _v0.1_.



## Licensing

Any/all code pertaining to Limeade is under the
[AGPLv3 license](https://choosealicense.com/licenses/agpl-3.0/)
unless specified otherwise.

> [!WARNING]
**If you contribute code to any of these respositories, it is
assumed that your contribution is under the AGPLv3 license, unless
expressly specified within that project. If you wish for your
contributions to be licensed differently, _you must say so_,
or else your contribution will be assumed to be under the AGPLv3.
Note also that any code whose license is incompatible will be
rejected to prevent the programs' licensing from being tainted.**

## Technical Details

Limeade's client system is in two parts: a kernel module for
collecting system call data (called the LCE (Limeade Client Engine),
and a program for reading that data, acquiring more data about the
system's state, and sending it. Limeade operates through an SSH
subsystem for both security and convenience; every Linux machine
already has SSH, and no other system would be as intuitive to develop
as SSH while keeping system compatibility and security.

The receiver system lies on the other side of the subsystem. It
collects all data the client sends, manages the connection, and
serializes the data into a database, along with its logs.

Both the client and the server utilize a system user called
`limeade`, along with a user group of the same name. This user and
group along can:

 - Read data from the LCE
 - Read the configurations for the client/server
 - Read/write the database

Only `root` can edit the INI configuration files the programs use.

## Installation

Workin' on it.

## Documentation

Workin' on it

