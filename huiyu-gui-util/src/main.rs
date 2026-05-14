use chrono::Local;
use huiyu_gui_util::util::str_util;
use huiyu_gui_util::util::time_util::{format_time, format_time_date, format_time_normal};

fn main() {

    let now = Local::now();
    println!("time {}",format_time(&now,"%Y-%m-%d %H:%M:%S"));
    println!("time {}",format_time_date(&now));
    println!("time {}",format_time_normal(&now));
    println!("Hello, world!");

    let x = "-23";
    let y = "32";
    println!(" x {} is number? {}",x,str_util::is_number(x));
    println!(" y {} is number? {}",y,str_util::is_number(y));
    println!(" x {} is all diget? {}",x,str_util::is_all_digits(x));
    println!(" y {} is all diget? {}",y,str_util::is_all_digits(y));

    println!("{} is number? {} ","ddf",str_util::is_number("ddf"));
    println!("{} is number? {} ","+23",str_util::is_number("+23"));
    println!("{} is number? {} ","-23",str_util::is_number("-23"));
    println!("{} is number? {} ","34",str_util::is_number("34"));
    println!("{} is number? {} ","+",str_util::is_number("+"));
    println!("{} is number? {} ","-",str_util::is_number("-"));
}
