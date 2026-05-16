use std::collections::HashMap;

use crate::ast::{Expression, Program, Statement};
use crate::object::Object;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Environment {
    // 変数をMapとして保持する
    store: HashMap<String, Object>,
}

impl Environment {
    pub(crate) fn new() -> Self {
        Self {
            store: HashMap::new(),
        }
    }

    pub(crate) fn get(&self, name: &str) -> Option<&Object> {
        self.store.get(name)
    }

    fn set(&mut self, name: impl Into<String>, value: Object) {
        self.store.insert(name.into(), value);
    }
}

pub(crate) fn eval_program(program: &Program, environment: &mut Environment) {
    for statement in &program.statements {
        eval_statement(statement, environment);
    }
}

fn eval_statement(statement: &Statement, environment: &mut Environment) {
    match statement {
        Statement::Let(statement) => {
            if let Some(value) = eval_expression(&statement.value, environment) {
                environment.set(statement.name.value.clone(), value);
            }
        }
    }
}

fn eval_expression(expression: &Expression, environment: &Environment) -> Option<Object> {
    match expression {
        Expression::IntegerLiteral(value) => Some(Object::Integer(value.value)),
        Expression::Identifier(identifier) => environment.get(&identifier.value).cloned(),
        Expression::Infix(infix) => {
            let left = eval_expression(&infix.left, environment)?;
            let right = eval_expression(&infix.right, environment)?;

            match (infix.operator.as_str(), left, right) {
                ("+", Object::Integer(left), Object::Integer(right)) => {
                    Some(Object::Integer(left + right))
                }
                _ => None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object::Object;
    use crate::parser::Parser;

    #[test]
    fn eval_let_statement_stores_integer_in_environment() {
        let input = "let x = 5;";

        let mut parser = Parser::new(input);
        let program = parser.parse_program();

        let mut environment = Environment::new();
        eval_program(&program, &mut environment);

        assert_eq!(environment.get("x"), Some(&Object::Integer(5)));
    }

    #[test]
    fn eval_let_statement_stores_infix_expression_result_in_environment() {
        let input = "let x = 1 + 2;";

        let mut parser = Parser::new(input);
        let program = parser.parse_program();

        let mut environment = Environment::new();
        eval_program(&program, &mut environment);

        assert_eq!(environment.get("x"), Some(&Object::Integer(3)));
    }

    #[test]
    fn eval_let_statement_stores_identifier_left_infix_expression_result_in_environment() {
        let input = r#"let x = 1 + 2;
let y = x + 1;"#;

        let mut parser = Parser::new(input);
        let program = parser.parse_program();

        let mut environment = Environment::new();
        eval_program(&program, &mut environment);

        assert_eq!(environment.get("x"), Some(&Object::Integer(3)));
        assert_eq!(environment.get("y"), Some(&Object::Integer(4)));
    }

    #[test]
    fn eval_let_statement_stores_identifier_right_infix_expression_result_in_environment() {
        let input = r#"let x = 1 + 2;
let y = 1 + x;"#;

        let mut parser = Parser::new(input);
        let program = parser.parse_program();

        let mut environment = Environment::new();
        eval_program(&program, &mut environment);

        assert_eq!(environment.get("x"), Some(&Object::Integer(3)));
        assert_eq!(environment.get("y"), Some(&Object::Integer(4)));
    }
}
