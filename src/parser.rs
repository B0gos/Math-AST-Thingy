use std::{iter::Peekable, vec::IntoIter};

use crate::ast::{Expr, Operator};
use crate::lexer::Token;

type Tokens = Peekable<IntoIter<Token>>;

pub fn parse(tokens: Vec<Token>) -> Result<Expr, String> {
    let mut tokens = tokens.into_iter().peekable();
    let tree = expression(&mut tokens)?;
    // Extra tokens usually mean a missing operator or an unmatched ')'.
    match tokens.next() {
        Some(extra) => Err(format!("Unexpected token {extra:?} after expression")),
        None => Ok(tree),
    }
}

// Read addition and subtraction. Each side can be a whole multiplication or division.
fn expression(tokens: &mut Tokens) -> Result<Expr, String> {
    let mut left = term(tokens)?;
    while let Some(&Token::Operator(op)) = tokens.peek() {
        if !matches!(op, Operator::Add | Operator::Subtract) {
            break;
        }
        let _ = tokens.next(); // Use up the operator we just looked at.
        let right = term(tokens)?;
        left = binary(op, left, right);
    }
    Ok(left)
}

// Read multiplication and division. Build the tree from left to right.
fn term(tokens: &mut Tokens) -> Result<Expr, String> {
    let mut left = factor(tokens)?;
    while let Some(&Token::Operator(op)) = tokens.peek() {
        if !matches!(op, Operator::Multiply | Operator::Divide) {
            break;
        }
        let _ = tokens.next();
        let right = factor(tokens)?;
        left = binary(op, left, right);
    }
    Ok(left)
}

// A factor is a number or an expression inside parentheses.
fn factor(tokens: &mut Tokens) -> Result<Expr, String> {
    match tokens.next() {
        Some(Token::Number(number)) => Ok(Expr::Number(number)),
        Some(Token::LeftParen) => {
            let inside = expression(tokens)?;
            if tokens.next() != Some(Token::RightParen) {
                return Err("Expected ')'".into());
            }
            Ok(inside)
        }
        _ => Err("Expected a number or '('".into()),
    }
}

fn binary(op: Operator, left: Expr, right: Expr) -> Expr {
    Expr::Binary {
        op,
        left: Box::new(left),
        right: Box::new(right),
    }
}
