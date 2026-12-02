use super::*;

#[test]
fn test_config() {
    let c = GlobalConfig::new(None);
    println!("db_directory from conf: {0}", c.db_directory);
    println!("logfile from conf: {0}", c.log_file);
}

#[test]
fn test_output_defaults_use_history_directory() {
    let c = GlobalConfig {
        db_directory: String::new(),
        log_file: String::new(),
    }
    .populate_from_dflt();

    assert_eq!(c.db_directory(), "/etc/limeade/history");
    assert_eq!(c.log_file(), "/etc/limeade/history/limeade-receiver.log");
}