use crate::ast::{Expression, Identifier, IntegerLiteral, LetStatement, Program, Statement};
use crate::lexer::Lexer;
use crate::token::{Token, TokenType};

pub(crate) struct Parser {
    lexer: Lexer,
    cur_token: Token,
    peek_token: Token,
}

impl Parser {
    pub(crate) fn new(input: &str) -> Self {
        let mut parser = Self {
            lexer: Lexer::new(input),
            // 現在のトークン
            cur_token: Token::new(TokenType::Illegal, ""),
            // 次のトークン
            peek_token: Token::new(TokenType::Illegal, ""),
        };

        parser.next_token();
        parser.next_token();
        parser
    }

    pub(crate) fn parse_program(&mut self) -> Program {
        let mut program = Program { statements: vec![] };

        while self.cur_token.token_type != TokenType::Eof {
            if let Some(statement) = self.parse_statement() {
                program.statements.push(statement);
            }

            self.next_token();
        }

        program
    }

    fn next_token(&mut self) {
        self.cur_token = self.peek_token.clone();
        self.peek_token = self.lexer.next_token();
    }

    fn parse_statement(&mut self) -> Option<Statement> {
        match self.cur_token.token_type {
            TokenType::Let => self.parse_let_statement(),
            _ => None,
        }
    }

    fn parse_let_statement(&mut self) -> Option<Statement> {
        let token = self.cur_token.clone();

        if !self.expect_peek(TokenType::Ident) {
            return None;
        }

        let name = Identifier {
            token: self.cur_token.clone(),
            value: self.cur_token.literal.clone(),
        };

        if !self.expect_peek(TokenType::Assign) {
            return None;
        }

        self.next_token();
        let value = self.parse_expression()?;

        if self.peek_token_is(TokenType::Semicolon) {
            self.next_token();
        }

        Some(Statement::Let(LetStatement { token, name, value }))
    }

    fn parse_expression(&self) -> Option<Expression> {
        match self.cur_token.token_type {
            TokenType::Ident => Some(Expression::Identifier(Identifier {
                token: self.cur_token.clone(),
                value: self.cur_token.literal.clone(),
            })),
            TokenType::Int => {
                let value = self.cur_token.literal.parse::<i64>().ok()?;

                Some(Expression::IntegerLiteral(IntegerLiteral {
                    token: self.cur_token.clone(),
                    value,
                }))
            }
            _ => None,
        }
    }

    fn expect_peek(&mut self, token_type: TokenType) -> bool {
        if self.peek_token_is(token_type) {
            self.next_token();
            true
        } else {
            false
        }
    }

    fn peek_token_is(&self, token_type: TokenType) -> bool {
        self.peek_token.token_type == token_type
    }
}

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
