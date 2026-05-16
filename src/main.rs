mod ast;
mod evaluator;
mod lexer;
mod object;
mod parser;
mod token;

use evaluator::{Environment, eval_program};
use object::Object;
use parser::Parser;

fn main() {
    let input = r#"let x = 1 + 2;
let y = x + 1;"#;

    let mut parser = Parser::new(input);
    let program = parser.parse_program();
    let mut environment = Environment::new();

    eval_program(&program, &mut environment);

    println!("input: {input}");
    print_binding("x", &environment);
    print_binding("y", &environment);
}

fn print_binding(name: &str, environment: &Environment) {
    if let Some(Object::Integer(value)) = environment.get(name) {
        println!("{name} = {value}");
    }
}
