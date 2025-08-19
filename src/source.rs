use nom::{IResult, error::Error};

use crate::tokentools::{self, *};

#[derive(Debug)]
pub enum Condition {
    Comparison {
        left: Box<Condition>,
        op: CompareOp,
        right: Box<Condition>,
    },
    Logical {
        left: Box<Condition>,
        op: LogicalOp,
        right: Box<Condition>,
    },
    Identifier(String),
    Number(f64),
    String(String),
}

impl Condition {
    pub fn result_from_current(input: &str, current_condition: Box<Condition>) -> IResult<&str, Box<Condition>> {
        IResult::Ok((input, current_condition))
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
        matches!(input, "=" | ">" | "<" | ">=" | "<=" | "!=")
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
    pub fn box_compareop_from(
        left_box: Box<Condition>,
        right_box: Box<Condition>,
        operation: CompareOp,
    ) -> Box<Condition> {
        Box::new(Condition::Comparison {
            left: left_box,
            op: operation,
            right: right_box,
        })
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
        left_box: Box<Condition>,
        right_box: Box<Condition>,
        operation: LogicalOp,
    ) -> Box<Condition> {
        Box::new(Condition::Logical {
            left: left_box,
            op: operation,
            right: right_box,
        })
    }
}

pub fn parse_logical(input: &str) -> IResult<&str, Box<Condition>> {
    let (mut input_rem, mut current_condition) = parse_compare(input)?;

    if input_rem.starts_with(')') || input_rem.is_empty() {
        return Condition::result_from_current(input_rem, current_condition);
    }

    loop {
        let (next_input, token) = scan_token(input_rem)?;
        match token {
            Token::Other(a) if LogicalOp::is_logical_op(a) => {
                let (after_rhs, rhs) = parse_compare(next_input)?;
                current_condition =
                    LogicalOp::box_logicalop_from(current_condition, rhs, LogicalOp::from_op_str(a));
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
            return Condition::result_from_current(input_rem, current_condition);
        }
    }
}
pub fn parse_compare(mut input: &str) -> IResult<&str, Box<Condition>> {
    let (new_input,mut token)=scan_token(input)?;
    let a=Token::to_condition(&token, new_input)?;
    println!("{:?}",a);
    if input.is_empty() {
        return Ok(a);
    }
    input=a.0;
    (input,token)=scan_token(input)?;
    match token {
        Token::Other(op) if CompareOp::is_compare_op(op) =>{
            (input,token)=scan_token(input)?;
            println!("prochain input {} {token:?}",input);
            let b=token.to_condition(input)?;
            input=b.0;
            let current=CompareOp::box_compareop_from(a.1, b.1,CompareOp::from_op_str(op));
            if input.is_empty() {
                Ok((input,current))
            }else {
                (input,token)=scan_token(input)?;
                let c=parse_compare(input)?; 
                input=c.0;
                Ok((input, LogicalOp::box_logicalop_from(current, c.1, LogicalOp::from_op_str("AND")) ) ) 
             
            }

        },
        _=>{
             Ok(a)
        }
    }
}

pub fn parse_logical_factor(input: &str) -> IResult<&str, Box<Condition>> {
    let (after_condition, condition) = parse_logical(input)?;
    let (after_paren, token) = scan_token(after_condition)?;

    match token {
        Token::Other(")") => Condition::result_from_current(after_paren, condition),
        _ => Err(nom::Err::Error(Error::new(
            after_paren,
            nom::error::ErrorKind::Digit,
        ))),
    }
}
