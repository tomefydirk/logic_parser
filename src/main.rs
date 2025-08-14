use nom::{IResult, bytes::complete::tag, bytes::complete::take_while1};

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub fn parse_name(input: &str) -> IResult<&str, String> {
    let (rest, first) = take_while1(is_ident_start)(input)?;

    let (rest, rest_chars) = take_while1(is_ident_char)(rest)?;
    Ok((rest, format!("{}{}", first, rest_chars)))
}

pub fn parse_string(input: &str) -> IResult<&str, String> {
    let (rest, _) = tag("\"")(input)?; 
    let (rest, content) = take_while1(|c: char| c != '"')(rest)?; 
    let (rest, _) = tag("\"")(rest)?;
    Ok((rest, content.to_string()))
}

fn main() {
    println!("{:?}", parse_name("hello_123_2_cool world")); // Ok((" world", "hello123"))
    println!("{:?}", parse_name("_abc42+1")); // Ok(("+1", "_abc42"))
}
