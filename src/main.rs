mod ast;
mod lexer;
mod parser;

fn main() {
    
    // Get user input n stuff
    println!("Enter a basic math expression: ");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("Failed to read input");

    // Split the input into tokens, build the tree, then print it or an error.
    match lexer::lex(&input).and_then(parser::parse) {
        Ok(tree) => {
            println!("\nResulting AST in scheme-like format:");
            println!("{tree}");
        }
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests;
