use nom::IResult;

use crate::tokentools::scan_token;
use crate::tokentools::*;
pub enum Expr {
    Comparison {
        left: Box<Elmt>,
        op: CompareOp,
        right: Box<Elmt>,
    },
    Logical {
        left: Box<Elmt>,
        op: LogicalOp,
        right: Box<Elmt>,
    },
}

pub enum CompareOp {
    Eq,
    Neq,
    Lt,
    Lte,
    Gt,
    Gte,
}

pub enum LogicalOp {
    And,
    Or,
}

impl CompareOp {
    pub fn is_compare_op(input: &str) -> bool {
        matches!(input, "=" | ">=" | "<=" | "=!")
    }
}

impl LogicalOp {
    pub fn is_logical_op(input: &str) -> bool {
        matches!(input, "OR" | "AND")
    }
}

pub enum Elmt {
    Identifier(String),
    Number(f64),
    String(String),
    Other(Box<Expr>),
}

pub fn parse_condition(mut input: &str) -> IResult<&str, Expr> {
    while input.is_empty() {
        let a = scan_token(input)?;
        input = a.0;

        match a.1 {
            Token::Number(_) => {}
            Token::String(_) => {}
            Token::Other(str_token) => {
                if LogicalOp::is_logical_op(str_token) {
                    todo!()
                } else if CompareOp::is_compare_op(str_token) {
                    todo!()
                } else {
                    todo!()
                }
            }
        }
    }
    todo!()
}
pub fn parse_compare(input: &str) ->IResult<&str, Elmt>{
    todo!()
}
pub fn parse_logic(input: &str) -> IResult<&str, Elmt> {
    todo!()
}
pub fn parse_factor(input: &str) -> IResult<&str, Elmt> {
    todo!()
}
