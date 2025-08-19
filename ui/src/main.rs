use crate::style::unit::Unit;

mod vdom;
mod layout;
pub mod style;

fn main() {
    println!("Vdom, world!");

    let str = "27px";
    let u = Unit::str_to_unit(str).unwrap();
    println!("{} ",u)
}


fn test_diff_vdom(){
}