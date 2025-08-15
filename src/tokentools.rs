use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{digit1, space0};
use nom::combinator::opt;
use nom::error::Error;
use nom::{IResult, Parser, bytes::complete::take_while1};

use crate::source::Expr;

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[derive(Debug)]
pub enum Token<'a> {
    Number(f64),
    String(String),
    FieldName(String),
    Other(&'a str),
}

impl<'a> From<&'a str> for Token<'a> {
    fn from(value: &'a str) -> Self {
        Token::Other(value)
    }
}

impl From<String> for Token<'_> {
    fn from(value: String) -> Self {
        Token::String(value)
    }
}

impl From<f64> for Token<'_> {
    fn from(value: f64) -> Self {
        Token::Number(value)
    }
}

//pub fn :
pub fn tag_float(input: &str) -> IResult<&str, f64> {
    let (rest, first_part) = digit1(input)?;
    let (rest2, point) = opt(tag(".")).parse(rest)?;
    if point.is_some() {
        let (rest3, second_part) = digit1(rest2)?;
        Ok((
            rest3,
            format!("{first_part}.{second_part}").parse().map_err(|_| {
                nom::Err::Error(nom::error::Error::new(input, nom::error::ErrorKind::Digit))
            })?,
        ))
    } else {
        Ok((
            rest,
            format!("{first_part}.0").parse().map_err(|_| {
                nom::Err::Error(nom::error::Error::new(input, nom::error::ErrorKind::Digit))
            })?,
        ))
    }
}

pub fn tag_name(input: &str) -> IResult<&str, String> {
    let (rest, first) = take_while1(is_ident_start)(input)?;

    let (rest, rest_chars) = opt(take_while1(is_ident_char)).parse(rest)?;
    match rest_chars {
        Some(val) => Ok((rest, format!("{}{}", first, val))),
        None => Ok((rest, first.to_string())),
    }
}

pub fn tag_string(input: &str) -> IResult<&str, String> {
    let (rest, _) = tag("\"")(input)?;
    let (rest, content) = take_while1(|c: char| c != '"')(rest)?;
    let (rest, _) = tag("\"")(rest)?;
    Ok((rest, content.to_string()))
}
//other scan_token :
pub fn scan_float(input: &str) -> IResult<&str, Token> {
    let a = tag_float(input)?;

    let b: Token = a.1.into();
    Ok((a.0, b))
}

pub fn scan_name(input: &str) -> IResult<&str, Token> {
    let a = tag_name(input)?;

    let b: Token = Token::FieldName(a.1);
    Ok((a.0, b))
}

pub fn scan_string(input: &str) -> IResult<&str, Token> {
    let a = tag_string(input)?;

    let b: Token = a.1.into();
    Ok((a.0, b))
}
pub fn scan_other(input: &str) -> IResult<&str, Token> {
    let a = alt((
        tag("OR"),
        tag("AND"),
        tag("or"),
        tag("and"),
        tag("<="),
        tag(">="),
        tag("!="),
        tag("="),
        tag("<"),
        tag(">"),
        tag("("),
        tag(")"),
     
    ))
    .parse(input)?;

    let b: Token = a.1.into();
    Ok((a.0, b))
}
//scan_token :
pub fn scan_token(input: &str) -> IResult<&str, Token> {
    let a = alt((scan_float, scan_other, scan_name, scan_string)).parse(input.trim())?;
    Ok((a.0.trim(),a.1))
}

impl Token<'_> {
    pub fn to_expr<'a>(&self, input: &'a str) -> IResult<&'a str, Box<Expr>> {
        match self {
            Token::Number(n) => Ok((input, Box::new(Expr::Number(*n)))),
            Token::String(f) => Ok((input, Box::new(Expr::String(f.clone())))),
            Token::FieldName(a) => Ok((input, Box::new(Expr::Identifier(a.clone())))),
            Token::Other(_) =>{
                println!("erorr here");
                Err(nom::Err::Error(Error::new(
                input,
                nom::error::ErrorKind::Digit,
            )))
            } ,
        }
    }
}
