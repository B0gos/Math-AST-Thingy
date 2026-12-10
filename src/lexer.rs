use crate::ast::Operator;

// A token is one piece of the input, like a number, +, or (.
#[derive(Debug, PartialEq, Eq)]
pub enum Token {
    Number(String),
    Operator(Operator),
    LeftParen,
    RightParen,
}

// Turn the input text into a list of tokens for the parser.
pub fn lex(input: &str) -> Result<Vec<Token>, String> {
    let mut chars = input.chars().peekable();
    let mut tokens = Vec::new();

    while let Some(ch) = chars.next() {
        let token = match ch {
            '0'..='9' => {
                // Keep nearby digits together so 12 becomes one token.
                let mut number = ch.to_string();
                while let Some(digit) = chars.next_if(char::is_ascii_digit) {
                    number.push(digit);
                }
                Token::Number(number)
            }
            '+' => Token::Operator(Operator::Add),
            '-' => Token::Operator(Operator::Subtract),
            '*' => Token::Operator(Operator::Multiply),
            '/' => Token::Operator(Operator::Divide),
            '(' => Token::LeftParen,
            ')' => Token::RightParen,
            // Spaces between tokens do not change the expression.
            ch if ch.is_whitespace() => continue,
            _ => return Err(format!("Unexpected character '{ch}'")),
        };
        tokens.push(token);
    }
    Ok(tokens)
}
