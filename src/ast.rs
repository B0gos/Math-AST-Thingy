use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

// Each part of the tree is either a number or an operation with two children.
pub enum Expr {
    Number(String),
    Binary {
        op: Operator,
        // Boxes hold the child nodes so the tree can have any number of levels.
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

// Print an operation as (operator left right), like (+ 1 2).
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(number) => f.write_str(number),
            Self::Binary { op, left, right } => {
                let symbol = match op {
                    Operator::Add => '+',
                    Operator::Subtract => '-',
                    Operator::Multiply => '*',
                    Operator::Divide => '/',
                };
                write!(f, "({symbol} {left} {right})")
            }
        }
    }
}
