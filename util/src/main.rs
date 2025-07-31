use chrono::Local;
use util::util::time_util::{format_time, format_time_date, format_time_normal};

fn main() {

    let now = Local::now();
    println!("time {}",format_time(&now,"%Y-%m-%d %H:%M:%S"));
    println!("time {}",format_time_date(&now));
    println!("time {}",format_time_normal(&now));
    println!("Hello, world!");
}
