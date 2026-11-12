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

Limeade lives in a variety of other repositories. However, the
programs' install scripts, packaging scripts, and documentation will
live here when the time comes to develope them.

These repositories are as follows:

- **[liblimeade](https://github.com/ingenuineintel/liblimeade)**, which defines
  the network protocol Limeade uses<br>![liblimeade code size in bytes](https://img.shields.io/github/languages/code-size/ingenuineintel/liblimeade) ![liblimeade top lang](https://img.shields.io/github/languages/top/ingenuineintel/liblimeade?color=orange) ![liblimeade license](https://img.shields.io/github/license/ingenuineintel/liblimeade)
- **[Limeade Client](https://github.com/ingenuineintel/limeade-client)**, which
  is the client-side agent<br>![limeade-client code size in bytes](https://img.shields.io/github/languages/code-size/ingenuineintel/limeade-client) ![limeade-client top lang](https://img.shields.io/github/languages/top/ingenuineintel/limeade-client?color=orange) ![limeade-client license](https://img.shields.io/github/license/ingenuineintel/limeade-client)
- **[Limeade Receiver](https://github.com/ingenuineintel/limeade-receiver)**,
  which is the server-side agent<br>![limeade-receiver code size in bytes](https://img.shields.io/github/languages/code-size/ingenuineintel/limeade-receiver) ![limeade-receiver top lang](https://img.shields.io/github/languages/top/ingenuineintel/limeade-receiver?color=orange) ![limeade-receiver](https://img.shields.io/github/license/ingenuineintel/limeade-receiver)


In the future, there'll be more repositories:
 
 - [Limeade TUI](#), for analyzing Limeade data from the command line
 - [Limeade GUI](#), for analyzing Limeade data from the browser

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

