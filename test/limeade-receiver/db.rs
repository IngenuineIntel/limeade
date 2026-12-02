use super::*;

#[test]
fn packet_inserts_match_schema() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(DB_INIT).unwrap();
    conn.execute(
        INS_INTRO,
        params![1, 2, "host", "kernel", "distro", "user", "cpu", "vendor", 4, 8, 16, 999],
    )
    .unwrap();
    conn.execute(INS_EVENTS, params![1, 2, 3, "open", "arg1", "arg2", 0])
        .unwrap();
    let compressed = zstd::stream::encode_all(b"[]".as_slice(), 5).unwrap();
    conn.execute(INS_PROC, params![1, 2, compressed]).unwrap();
    conn.execute(INS_PERF, params![1, 2, 3, 4, 5, 6, 7])
        .unwrap();
    let syscall: String = conn
        .query_row("SELECT syscall FROM events", [], |row| row.get(0))
        .unwrap();
    assert_eq!(syscall, "open");
    let compressed: Vec<u8> = conn
        .query_row("SELECT data FROM procs", [], |row| row.get(0))
        .unwrap();
    let process_snapshot = zstd::stream::decode_all(compressed.as_slice()).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&process_snapshot).unwrap(),
        Value::Array(vec![])
    );
    let timestamp: (u32, u32) = conn
        .query_row("SELECT ts_s, ts_ms FROM perf", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap();
    assert_eq!(timestamp, (1, 2));
}

#[test]
fn initializes_database_schema() {
    let directory = std::env::temp_dir().join(format!(
        "limeade-receiver-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&directory).unwrap();
    let store = PacketSerializer::connect(&directory.to_string_lossy().into_owned()).unwrap();
    let entry = std::fs::read_dir(&directory)
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    assert_eq!(
        entry.metadata().unwrap().permissions().mode() & 0o777,
        0o660
    );
    drop(store);
    std::fs::remove_dir_all(directory).unwrap();
}