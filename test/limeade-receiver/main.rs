use super::*;
use std::io::Write;

#[test]
fn detects_closed_input_after_buffered_data_is_drained() {
    let mut descriptors = [0; 2];
    assert_eq!(unsafe { libc::pipe(descriptors.as_mut_ptr()) }, 0);
    assert_eq!(
        unsafe { libc::write(descriptors[1], b"x".as_ptr().cast(), 1) },
        1
    );
    unsafe { libc::close(descriptors[1]) };
    assert!(!input_closed(descriptors[0]));
    let mut byte = 0u8;
    assert_eq!(
        unsafe { libc::read(descriptors[0], (&mut byte as *mut u8).cast(), 1) },
        1
    );
    assert!(input_closed(descriptors[0]));
    unsafe { libc::close(descriptors[0]) };
}

#[test]
fn log_file_is_group_writable_and_appends() {
    let directory = std::env::temp_dir().join(format!(
        "limeade-receiver-log-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&directory).unwrap();
    let path = directory.join("receiver.log");
    let path = path.to_str().unwrap();
    let mut first = open_log_file(path).unwrap();
    assert_eq!(
        first.metadata().unwrap().permissions().mode() & 0o777,
        0o660
    );
    first.write_all(b"first").unwrap();
    open_log_file(path).unwrap().write_all(b" second").unwrap();
    first.write_all(b" third").unwrap();
    assert_eq!(std::fs::read_to_string(path).unwrap(), "first second third");
    assert!(open_log_file(&directory.join("missing/log").to_string_lossy()).is_err());
    std::fs::remove_dir_all(directory).unwrap();
}