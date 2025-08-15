use crate::tokentools::{scan_token};

mod source;
mod tokentools;



fn main() {
    println!("{:?}", scan_token("or")); // Ok((" world", "hello123"))
    println!("{:?}", scan_token("_abc42+1")); // Ok(("+1", "_abc42"))
}
