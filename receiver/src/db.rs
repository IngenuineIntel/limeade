// db.rs

pub mod db {
    use std::ffi::CStr;
    use std::fs::{OpenOptions, Permissions};
    use std::io::Write;
    use std::os::raw::c_char;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    use std::path::PathBuf;

    use chrono::Local;
    use rusqlite::{params, Connection, Result};
    use serde_json::{Map, Value};
    use flate2::Compression;
    use flate2::write::ZlibEncoder;

    use crate::compat::limeade;

    const DB_INIT: &str = include_str!("sql/init.sql");
    const INS_INTRO: &str = include_str!("sql/ins_intro.sql");
    const INS_EVENTS: &str = include_str!("sql/ins_events.sql");
    const INS_PROC: &str = include_str!("sql/ins_proc.sql");
    const INS_PERF: &str = include_str!("sql/ins_perf.sql");

    fn c_string(value: *const c_char) -> String {
        if value.is_null() {
            return String::new();
        }
        unsafe { CStr::from_ptr(value).to_string_lossy().into_owned() }
    }

    macro_rules! c_arr {
        ($arr:expr, $sz:expr) => {
            unsafe { std::slice::from_raw_parts($arr, $sz as usize) }
        };
    }

    fn resolve_db_path(dir: &String) -> PathBuf {
        PathBuf::from(dir).join(Local::now().format("%m-%d-%Y_%H-%M-%S-%.3f.db").to_string())
    }

    pub struct PacketSerializer {
        conn: rusqlite::Connection,
    }

    impl PacketSerializer {
        pub fn connect(db_directory: &String) -> Result<Self, Box<dyn std::error::Error>> {
            let path = resolve_db_path(db_directory);
            let file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&path)?;
            file.set_permissions(Permissions::from_mode(0o660))?;
            let conn = Connection::open(path)?;
            conn.execute_batch(DB_INIT)?;

            Ok(Self { conn })
        }

        pub fn handle_packet(
            &self,
            pkt: &mut limeade::PacketData,
        ) -> Result<(), Box<dyn std::error::Error>> {
            match limeade::pkt_type(pkt) {
                limeade::TYPE_INTRO => {
                    let intro = limeade::parse_intro(pkt)?;
                    let timestamp = Local::now();

                    self.conn.execute(
                        INS_INTRO,
                        params![
                            timestamp.timestamp(),
                            timestamp.timestamp_subsec_millis(),
                            c_string(intro.hostname),
                            c_string(intro.kernelver),
                            c_string(intro.distro),
                            c_string(intro.origin_user),
                            c_string(intro.processor),
                            c_string(intro.vendor),
                            intro.nr_cores,
                            intro.ram_mbs,
                            intro.swap_mbs,
                            std::process::id()
                        ],
                    )?;
                }
                limeade::TYPE_EVENTS => {
                    let events = limeade::parse_events(pkt)?;
                    if events.events.is_null() {
                        return Err("events array is NULL".into());
                    }
                    let transaction = self.conn.unchecked_transaction()?;
                    for event in c_arr!(events.events, events.nr_events) {
                        transaction.execute(
                            INS_EVENTS,
                            params![
                                event.ts_s,
                                event.ts_ms,
                                event.pid,
                                c_string(event.syscall),
                                c_string(event.arg1),
                                c_string(event.arg2),
                                event.retval
                            ],
                        )?;
                    }
                    transaction.commit()?;
                }
                limeade::TYPE_PROC => {
                    /* snapshots are converted into JSON, then compressed via
                     * Zlib DEFLATE
                     * while JSON inside a database is (justifiably) considered
                     * unidiomatic, there was no more convenient way to store
                     * the data while keeping it compressed */
                    let procs = limeade::parse_proc(pkt)?;
                    if procs.procs.is_null() {
                        return Err("procs array is NULL".into());
                    }
                    let data = c_arr!(procs.procs, procs.total);
                    let mut arr = Vec::with_capacity(data.len());

                    for proc in data {
                        let mut obj = Map::new();
                        obj.insert("pid".into(), Value::Number(proc.pid.into()));
                        obj.insert("ppid".into(), Value::Number(proc.ppid.into()));
                        obj.insert("ruid".into(), Value::Number(proc.ruid.into()));
                        obj.insert("euid".into(), Value::Number(proc.euid.into()));
                        obj.insert("suid".into(), Value::Number(proc.suid.into()));
                        obj.insert("fsuid".into(), Value::Number(proc.fsuid.into()));
                        obj.insert("rgid".into(), Value::Number(proc.rgid.into()));
                        obj.insert("egid".into(), Value::Number(proc.egid.into()));
                        obj.insert("sgid".into(), Value::Number(proc.sgid.into()));
                        obj.insert("fsgid".into(), Value::Number(proc.fsgid.into()));
                        obj.insert("threads".into(), Value::Number(proc.threads.into()));
                        obj.insert("ram_kb".into(), Value::Number(proc.ram_kb.into()));
                        obj.insert("swap_kb".into(), Value::Number(proc.swap_kb.into()));
                        obj.insert("state".into(), Value::String(proc.state.to_string()));
                        obj.insert("cpu_user".into(), Value::Number(proc.cpu_user.into()));
                        obj.insert("cpu_sys".into(), Value::Number(proc.cpu_sys.into()));
                        obj.insert("name".into(), Value::String(c_string(proc.name)));
                        obj.insert("command".into(), Value::String(c_string(proc.command)));

                        arr.push(Value::Object(obj));
                    }

                    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
                    encoder.write_all(Value::Array(arr).to_string().as_bytes())?;

                    let transaction = self.conn.unchecked_transaction()?;
                    self.conn.execute(
                        INS_PROC,
                        params![procs.ts_s, procs.ts_ms, encoder.finish()?],
                    )?;
                    transaction.commit()?;
                }
                limeade::TYPE_PERF => {
                    let perf = limeade::parse_perf(pkt)?;
                    self.conn.execute(
                        INS_PERF,
                        params![
                            perf.ts_s,
                            perf.ts_ms,
                            perf.perc_cpu_user,
                            perf.perc_cpu_sys,
                            perf.mem_free_kb,
                            perf.mem_available_kb,
                            perf.mem_cached_kb,
                        ],
                    )?;
                }
                _ => {}
            }
            Ok(())
        }
    }
}
