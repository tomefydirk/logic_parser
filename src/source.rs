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

impl Expr {
    pub fn result_from_current(input: &str, current_expr: Box<Expr>) -> IResult<&str, Box<Expr>> {
        IResult::Ok((input, current_expr))
    }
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
    pub fn from_op_str(input: &str) -> Self {
        match input {
            a if a.eq_ignore_ascii_case("or") => Self::Or,
            b if b.eq_ignore_ascii_case("and") => Self::And,
            _ => Self::Or,
        }
    }
    pub fn box_logicalop_from(
        left_box: Box<Expr>,
        right_box: Box<Expr>,
        operation: LogicalOp,
    ) -> Box<Expr> {
        Box::new(Expr::Logical {
            left: left_box,
            op: operation,
            right: right_box,
        })
    }
}

pub fn parse_logical(input: &str) -> IResult<&str, Box<Expr>> {
    let (mut input_rem, mut current_expr) = parse_compare(input)?;

    if input_rem.starts_with(')') || input_rem.is_empty() {
        return Expr::result_from_current(input_rem, current_expr);
    }

    loop {
        let (next_input, token) = scan_token(input_rem)?;
        match token {
            Token::Other(a) if LogicalOp::is_logical_op(a) => {
                let (after_rhs, rhs) = parse_compare(next_input)?;
                current_expr =
                    LogicalOp::box_logicalop_from(current_expr, rhs, LogicalOp::from_op_str(a));
                input_rem = after_rhs;

                println!("input_rem : {input_rem}");
            }
            a => {
                println!("here :: {a:?}");
                return Err(nom::Err::Error(Error::new(
                    input,
                    nom::error::ErrorKind::Digit,
                )));
            }
        }
        if input_rem.starts_with(')') || input_rem.is_empty() {
            return Expr::result_from_current(input_rem, current_expr);
        }
    }
}

pub fn parse_compare(mut input: &str) -> IResult<&str, Box<Expr>> {
    let a = scan_token(input)?;
    match a.1 {
        Token::Other("(") => {
            parse_logical_factor(a.0)
        },

        _ => {
            let b = a.1.to_expr(a.0)?;

            input = b.0;
            if input.is_empty()
                || input.starts_with("OR")
                || input.starts_with("AND")
                || input.starts_with("or")
                || input.starts_with("and")
                || input.starts_with(")")
            {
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
    }
}

pub fn parse_logical_factor(input: &str) -> IResult<&str, Box<Expr>> {
    let (after_expr, expr) = parse_logical(input)?;
    let (after_paren, token) = scan_token(after_expr)?;

    match token {
        Token::Other(")") => Expr::result_from_current(after_paren, expr),
        _ => Err(nom::Err::Error(Error::new(
            after_paren,
            nom::error::ErrorKind::Digit,
        ))),
    }
}
