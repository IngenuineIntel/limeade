// main.rs

const VERSION: &'static str = "v0.1";
const LICENSE: &'static str = "AGPLv3";
const COPYRIGHT: &'static str = "Copyright (c) 2026 IngenuineIntel <Roan Rothrock>";

use std::fs::{File, OpenOptions};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::{thread, time::Duration};

mod compat;
mod config;
mod db;
mod log;

use compat::limeade;
use config::GlobalConfig;
use db::db::PacketSerializer;

fn input_closed(fd: libc::c_int) -> bool {
    let mut descriptor = libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    };
    let ready = unsafe { libc::poll(&mut descriptor, 1, 0) };
    ready > 0
        && descriptor.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0
        && descriptor.revents & libc::POLLIN == 0
}

fn open_log_file(path: &str) -> std::io::Result<File> {
    match OpenOptions::new()
        .append(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
    {
        Ok(file) => {
            file.set_permissions(std::fs::Permissions::from_mode(0o660))?;
            Ok(file)
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            OpenOptions::new().append(true).open(path)
        }
        Err(error) => Err(error),
    }
}

fn main() {
    /* Initializes configuration for the program */
    let config_file = File::open("/etc/limeade/limeade-receiver.ini").ok();
    let config = GlobalConfig::new(config_file);
    log::log_init(open_log_file(config.log_file()).ok());

    info!("+++ LIMEADE RECEIVER {VERSION} +++");
    info!("{COPYRIGHT}");
    warn!("Licensed under the {LICENSE} license");
    dbg!("Debugging is enabled");

    let store = match PacketSerializer::connect(config.db_directory()) {
        Ok(store) => store,
        Err(error) => {
            err!("Failed to start database: {error}");
            std::process::exit(1);
        }
    };

    let mut ctx = match limeade::init() {
        Ok(ctx) => ctx,
        Err(error) => {
            err!("{error}");
            std::process::exit(1);
        }
    };

    thread::sleep(Duration::from_millis(1000));

    loop {
        match limeade::recv_wait(&mut ctx, 2000) {
            Ok(mut recvd) => {
                match store.handle_packet(&mut recvd) {
                    Ok(()) => {}
                    Err(error) => {
                        err!("Failed to serialize packet: {error}");
                    }
                };
                limeade::release_recvd(&mut recvd);
            }
            Err(limeade::Error { code, message }) => {
                if code == limeade::ERROR_NO_DATA as u32 {
                    if input_closed(ctx.rfd) {
                        crit!("SSH client disconnected; shutting down");
                        break;
                    }
                } else {
                    err!("Failed to receive packet: {message}");
                    // TODO send LIMEADE_CLOSED
                    break;
                }
            }
        }
    }

    limeade::destruct(&mut ctx);
}

#[cfg(test)]
#[path = "../../test/limeade-receiver/main.rs"]
mod tests;
