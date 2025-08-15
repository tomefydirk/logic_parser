use crate::{source::{parse_compare, parse_logical}, tokentools::scan_token};

mod source;
mod tokentools;



fn main() {
  //  println!("{:?}", parse_compare("name > g > 2")); // Ok((" world", "hello123"))
    println!("{:?}", parse_logical("(field1>2) OR (field_2>3 AND field_3>4)")); // Ok(("+1", "_abc42"))
}
