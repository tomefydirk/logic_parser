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
        Ok((input, current_condition))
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

    pub fn build(left: Box<Condition>, right: Box<Condition>, op: CompareOp) -> Box<Condition> {
        Box::new(Condition::Comparison { left, op, right })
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

    pub fn build(left: Box<Condition>, right: Box<Condition>, op: LogicalOp) -> Box<Condition> {
        Box::new(Condition::Logical { left, op, right })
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
        input_rem = next_input;

        match token {
            Token::Other(a) if LogicalOp::is_logical_op(a) => {
                let (after_rhs, rhs) = parse_compare(input_rem)?;
                current_condition = LogicalOp::build(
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
    let mut comparisons = Vec::<Box<Condition>>::new();

    loop {
        if new_input.trim().is_empty() || new_input.trim().starts_with(")") {
            break;
        }

        let old_input = new_input;
        let (next_input, token) = scan_token(new_input)?;
        new_input = next_input;

        match token {
            Token::Other(op) if CompareOp::is_compare_op(op) => {
                let (after_rhs, rhs) = parse_atom(new_input)?;
                let cmp = CompareOp::build(current, rhs, CompareOp::from_op_str(op));
                comparisons.push(cmp);
                current = comparisons.last().unwrap().clone();
                new_input = after_rhs;
            }
            _ => {
                new_input = old_input;
                break;
            }
        }
    }
    and_ification(comparisons, new_input)
}

pub fn parse_atom(input: &str) -> IResult<&str, Box<Condition>> {
    let (new_input, token) = scan_token(input)?;
    Token::to_condition(&token, new_input)
}

pub fn and_ification(mut comparisons: Vec<Box<Condition>>, input: &str) -> IResult<&str, Box<Condition>> {
    match comparisons.len() {
        0 => Err(nom::Err::Error(Error::new(input, nom::error::ErrorKind::Digit))),
        1 => Ok((input, comparisons.pop().unwrap())),
        _ => {
            let mut current = comparisons.remove(0);
            for cmp in comparisons {
                current = LogicalOp::build(current, cmp, LogicalOp::And);
            }
            Ok((input, current))
        }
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
