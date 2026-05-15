#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{Expression, Statement};

    #[test]
    fn parse_program_reads_let_statement() {
        let input = "let five = 5;";

        let mut parser = Parser::new(input);
        let program = parser.parse_program();

        assert_eq!(program.statements.len(), 1);

        let Statement::Let(statement) = &program.statements[0];

        assert_eq!(statement.token.literal, "let");
        assert_eq!(statement.name.value, "five");

        let Expression::IntegerLiteral(value) = &statement.value else {
            panic!("expected integer literal expression");
        };

        assert_eq!(value.value, 5);
    }
}
