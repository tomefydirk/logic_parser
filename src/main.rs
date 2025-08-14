enum Expr {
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

enum CompareOp {
    Eq, Neq, Lt, Lte, Gt, Gte
}

enum LogicalOp {
    And, Or
}

fn main() {
    println!("Hello, world!");
}
