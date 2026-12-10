mod ast;
mod lexer;
mod parser;

fn main() {
    let input = std::env::args().nth(1).unwrap_or_else(|| "1 + 2 * 3".into());
    // Split the input into tokens, build the tree, then print it or an error.
    match lexer::lex(&input).and_then(parser::parse) {
        Ok(tree) => println!("{tree}"),
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests;
