use std::time::{SystemTime, UNIX_EPOCH};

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