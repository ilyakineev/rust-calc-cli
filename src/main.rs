use std::env;

mod parser;
mod token;

use crate::parser::Parser;
use crate::token::tokenize;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: car <expression>");
        eprintln!("Example: => 7 + 4 * 3");
        std::process::exit(1);
    }
    let expression = args.join(" ");

    match tokenize(&expression) {
        Ok(tokens) => {
            let mut parser = Parser::new(tokens);
            match parser.parse_expression() {
                Ok(result) => {
                    println!("{}", result);
                }
                Err(e) => {
                    eprintln!("Parser error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("Tokenizer error: {}", e);
            std::process::exit(1);
        }
    }
}
