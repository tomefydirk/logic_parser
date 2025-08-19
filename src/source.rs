use nom::{IResult, error::Error};

use crate::tokentools::{self, *};

#[derive(Debug, Clone)]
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
    pub fn result_from_current(
        input: &str,
        current_condition: Box<Condition>,
    ) -> IResult<&str, Box<Condition>> {
        IResult::Ok((input, current_condition))
    }
}

#[derive(Debug, Clone)]

pub enum CompareOp {
    Eq,
    Neq,
    Lt,
    Lte,
    Gt,
    Gte,
}

#[derive(Debug, Clone)]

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
        left_box: &Box<Condition>,
        right_box: &Box<Condition>,
        operation: CompareOp,
    ) -> Box<Condition> {
        Box::new(Condition::Comparison {
            left: left_box.clone(),
            op: operation,
            right: right_box.clone(),
        })
    }
}

impl LogicalOp {
    pub fn is_logical_op(input: &str) -> bool {
        input.eq_ignore_ascii_case("or") || input.eq_ignore_ascii_case("and")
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

    println!("input_rem :: {input_rem}");
    loop {
        let (next_input, token) = scan_token(input_rem)?;
        input_rem=next_input;
        match token {
            Token::Other(a) if LogicalOp::is_logical_op(a) => {
                let (after_rhs, rhs) = parse_compare(input_rem)?;
                current_condition = LogicalOp::box_logicalop_from(
                    current_condition,
                    rhs,
                    LogicalOp::from_op_str(a),
                );
                input_rem = after_rhs;

                println!("input_rem : {input_rem}");
            }
            a => {
                println!("token invalid :: {a:?}");
                return Err(nom::Err::Error(Error::new(
                    input_rem,
                    nom::error::ErrorKind::Digit,
                )));
            }
        }
        if input_rem.starts_with(')') || input_rem.is_empty() {
            return Condition::result_from_current(input_rem, current_condition);
        }
    }
}
pub fn parse_compare(input: &str) -> IResult<&str, Box<Condition>> {
    if input.trim().starts_with("(") {
        let (new_input, _) = scan_token(input)?;
        return parse_logical_factor(new_input);
    }
    let (mut new_input, mut current) = parse_atom(input)?;
    let mut a = Vec::<Box<Condition>>::new();
    loop {
      
        let token;
        let old_input=new_input;
        if new_input.trim().is_empty() || new_input.trim().starts_with(")") {
            break;
        }
        (new_input, token) = scan_token(new_input)?;
        match token {
            Token::Other(op) if CompareOp::is_compare_op(op) => {
                let new_current = parse_atom(new_input)?;
                let element = CompareOp::box_compareop_from(
                    &current,
                    &new_current.1,
                    CompareOp::from_op_str(op),
                );
                a.push(element);
                current = new_current.1;
                new_input = new_current.0;
            }
            _ => {
                new_input=old_input;
                break;
            }
        }
    }
    and_ification(a, new_input)
}
pub fn parse_atom(input: &str) -> IResult<&str, Box<Condition>> {
    let (new_input, token) = scan_token(input)?;
    Token::to_condition(&token, new_input)
}
pub fn and_ification(a: Vec<Box<Condition>>, input: &str) -> IResult<&str, Box<Condition>> {
    let count = a.len();
    if count == 0 {
        Err(nom::Err::Error(Error::new(
            input,
            nom::error::ErrorKind::Digit,
        )))
    } else if count == 1 {
        Ok((input, a[0].clone()))
    } else {
        let mut current: Box<Condition> = a[0].clone();
        for i in 0..(count - 1) {
            let elm_plus_1 = a[i + 1].clone();
            current = LogicalOp::box_logicalop_from(current, elm_plus_1, LogicalOp::And);
        }
        Ok((input, current))
    }
}
pub fn parse_logical_factor(input: &str) -> IResult<&str, Box<Condition>> {
    let (after_condition, condition) = parse_logical(input)?;
    let (after_paren, token) = scan_token(after_condition)?;

    match token {
        Token::Other(")") => Condition::result_from_current(after_paren, condition),
        _ => {
            println!("after_parens:{after_paren}");

            Err(nom::Err::Error(Error::new(
                after_paren,
                nom::error::ErrorKind::Digit,
            )))
        }
    }
}
