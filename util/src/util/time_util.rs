use std::time::{SystemTime, UNIX_EPOCH};
use chrono::{DateTime, Local};

pub fn get_current_timestamp() -> u128 {
    get_current_time_millis()
}
pub fn get_current_time_millis() -> u128 {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("SystemTime before UNIX EPOCH!");

    duration.as_millis()
}

pub fn get_current_time_micros() -> u128 {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("SystemTime before UNIX EPOCH!");

    duration.as_micros()
}

pub fn get_current_time_nanos() -> u128 {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("SystemTime before UNIX EPOCH!");

    duration.as_nanos()
}

pub fn format_time_normal(time : &DateTime<Local>) -> String {
    Local::now();
    time.format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn format_time_date(time : &DateTime<Local>) -> String {
    Local::now();
    time.format("%Y-%m-%d").to_string()
}

pub fn format_time(time : &DateTime<Local>, format : &str) -> String {
    Local::now();
    time.format(format).to_string()
}