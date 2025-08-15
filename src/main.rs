use crate::{source::parse_compare, tokentools::scan_token};

mod source;
mod tokentools;



fn main() {
    println!("{:?}", parse_compare("name>g>2")); // Ok((" world", "hello123"))
    //println!("{:?}", scan_token("2")); // Ok(("+1", "_abc42"))
}
