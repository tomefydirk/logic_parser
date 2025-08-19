use crate::source::{parse_atom, parse_compare, parse_logical};

mod source;
mod tokentools;
mod eval;

fn main() {
    println!("{:?}", parse_logical("(1>1 OR 2=2>0) AND 1=1")); // Ok((" world", "hello123"))
   //  println!("{:?}", parse_atom("2")); // Ok(("+1", "_abc42"))
   println!("{:?}",(" )").trim().starts_with(")"));
}
