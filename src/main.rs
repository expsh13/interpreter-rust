mod ast;
mod evaluator;
mod lexer;
mod object;
mod parser;
mod token;

use evaluator::{Environment, eval_program};
use parser::Parser;

fn main() {
    let input = "let x = 2 + 3;";

    let mut parser = Parser::new(input);
    let program = parser.parse_program();
    let mut environment = Environment::new();

    eval_program(&program, &mut environment);

    println!("input: {input}");
    println!("x = {:?}", environment.get("x"));
}
