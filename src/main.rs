use crate::{source::{parse_compare, parse_logical}, tokentools::scan_token};

mod source;
mod tokentools;



fn main() {
  //  println!("{:?}", parse_compare("name > g > 2")); // Ok((" world", "hello123"))
    println!("{:?}", parse_logical("name > \"name2\" AND name > 3 AND bogositude >=2 ")); // Ok(("+1", "_abc42"))
}
