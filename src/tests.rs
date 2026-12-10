use crate::ast::Operator;
use crate::lexer::{lex, Token};
use crate::parser::parse;

#[test]
fn lexer_groups_digits_and_labels_symbols() {
    assert_eq!(
        lex("12 + (3)").unwrap(),
        vec![
            Token::Number("12".into()),
            Token::Operator(Operator::Add),
            Token::LeftParen,
            Token::Number("3".into()),
            Token::RightParen,
        ]
    );
    assert!(lex("2@3").is_err());
}

#[test]
fn parser_groups_operators() {
    for (input, expected) in [
        ("1+2*3", "(+ 1 (* 2 3))"),
        ("(1+2)*3", "(* (+ 1 2) 3)"),
        ("12 / 3 / 2", "(/ (/ 12 3) 2)"),
        ("9-(2*(3+4))", "(- 9 (* 2 (+ 3 4)))"),
    ] {
        assert_eq!(parse(lex(input).unwrap()).unwrap().to_string(), expected);
    }
}

#[test]
fn parser_rejects_malformed_expressions() {
    for input in ["", "2+", "(2", "1 2", "2)", "()"] {
        assert!(parse(lex(input).unwrap()).is_err(), "{input}");
    }
}
