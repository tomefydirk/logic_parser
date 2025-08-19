use crate::{
    source::{parse_compare, parse_logical},
};

mod source;
mod tokentools;
mod eval;

fn main() {
    println!("{:?}", parse_compare("name > g >s ")); // Ok((" world", "hello123"))
  //   println!("{:?}", parse_logical("(2>1=1>0)")); // Ok(("+1", "_abc42"))
}
