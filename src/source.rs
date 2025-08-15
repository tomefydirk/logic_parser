use nom::{IResult, error::Error};

use crate::tokentools::*;

#[derive(Debug)]
pub enum Expr {
    Comparison {
        left: Box<Expr>,
        op: CompareOp,
        right: Box<Expr>,
    },
    Logical {
        left: Box<Expr>,
        op: LogicalOp,
        right: Box<Expr>,
    },
    Not(Box<Expr>),
    Identifier(String),
    Number(f64),
    String(String),
}

#[derive(Debug)]

pub enum CompareOp {
    Eq,
    Neq,
    Lt,
    Lte,
    Gt,
    Gte,
}

#[derive(Debug)]

pub enum LogicalOp {
    And,
    Or,
}

impl CompareOp {
    pub fn is_compare_op(input: &str) -> bool {
        matches!(input, "=" | ">" | "<" | ">=" | "<=" | "=!")
    }
    pub fn from_op_str(input: &str) -> Self {
        match input {
            "=" => CompareOp::Eq,
            "!=" => CompareOp::Neq,
            "<" => CompareOp::Lt,
            "<=" => CompareOp::Lte,
            ">" => CompareOp::Gt,
            ">=" => CompareOp::Gte,

            _ => CompareOp::Eq,
        }
    }
}

impl LogicalOp {
    pub fn is_logical_op(input: &str) -> bool {
        matches!(input, "OR" | "AND")
    }
}

pub fn parse_expr(input: &str) -> IResult<&str, Box<Expr>> {
    todo!()
}

pub fn parse_compare(mut input: &str) -> IResult<&str, Box<Expr>> {
    let a = scan_token(input)?;
    let b = a.1.to_expr(a.0)?;

    input = b.0;
    if input.is_empty() {
        return Ok(b);
    }

    let a = scan_token(input)?;

    input = a.0;
    match a.1 {
        Token::Other(c) if CompareOp::is_compare_op(c) => {
          
            let d = parse_compare(input)?;

            input = d.0;

            Ok((
                input,
                Box::new(Expr::Comparison {
                    left: (b.1),
                    op: (CompareOp::from_op_str(c)),
                    right: (d.1),
                }),
            ))
        }

        _ => Err(nom::Err::Error(Error::new(
            input,
            nom::error::ErrorKind::Digit,
        ))),
    }
}
