use crate::token::{Token, TokenType, lookup_ident};

pub(crate) struct Lexer {
    input: Vec<char>,
    position: usize,      // 現在の文字位置
    read_position: usize, //次に読む文字位置
    ch: char,             // 現在の文字
}

impl Lexer {
    pub(crate) fn new(input: &str) -> Self {
        let mut lexer = Self {
            input: input.chars().collect(),
            position: 0,
            read_position: 0,
            ch: '\0',
        };

        lexer.read_char();
        lexer
    }

    fn read_char(&mut self) {
        self.ch = self.input.get(self.read_position).copied().unwrap_or('\0');
        self.position = self.read_position;
        self.read_position += 1;
    }

    pub(crate) fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        let token = match self.ch {
            '=' => Token::new(TokenType::Assign, "="),
            '+' => Token::new(TokenType::Plus, "+"),
            ',' => Token::new(TokenType::Comma, ","),
            ';' => Token::new(TokenType::Semicolon, ";"),
            '(' => Token::new(TokenType::LParen, "("),
            ')' => Token::new(TokenType::RParen, ")"),
            '{' => Token::new(TokenType::LBrace, "{"),
            '}' => Token::new(TokenType::RBrace, "}"),
            '\0' => Token::new(TokenType::Eof, ""),
            ch if is_letter(ch) => {
                let literal = self.read_identifier();
                let token_type = lookup_ident(&literal);
                return Token::new(token_type, literal);
            }
            ch if is_digit(ch) => {
                let literal = self.read_number();
                return Token::new(TokenType::Int, literal);
            }
            _ => Token::new(TokenType::Illegal, self.ch.to_string()),
        };

        self.read_char();
        token
    }

    // 文字列の読み取り
    fn read_identifier(&mut self) -> String {
        let start_position = self.position;

        while is_letter(self.ch) {
            self.read_char();
        }

        self.input[start_position..self.position].iter().collect()
    }

    // 数値の読み取り
    fn read_number(&mut self) -> String {
        let start_position = self.position;

        while is_digit(self.ch) {
            self.read_char();
        }

        self.input[start_position..self.position].iter().collect()
    }

    fn skip_whitespace(&mut self) {
        while self.ch.is_whitespace() {
            self.read_char();
        }
    }
}

fn is_letter(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '_'
}

fn is_digit(ch: char) -> bool {
    ch.is_ascii_digit()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token::TokenType;

    #[test]
    fn next_token_reads_let_statement_tokens() {
        let input = "let five = 5;";

        let tests = vec![
            (TokenType::Let, "let"),
            (TokenType::Ident, "five"),
            (TokenType::Assign, "="),
            (TokenType::Int, "5"),
            (TokenType::Semicolon, ";"),
            (TokenType::Eof, ""),
        ];

        let mut lexer = Lexer::new(input);

        for (expected_type, expected_literal) in tests {
            let token = lexer.next_token();

            assert_eq!(token.token_type, expected_type);
            assert_eq!(token.literal, expected_literal);
        }
    }

    #[test]
    fn next_token_reads_function_literal_tokens() {
        let input = r#"let add = fn(x, y) {
  x + y;
};"#;

        let tests = vec![
            (TokenType::Let, "let"),
            (TokenType::Ident, "add"),
            (TokenType::Assign, "="),
            (TokenType::Function, "fn"),
            (TokenType::LParen, "("),
            (TokenType::Ident, "x"),
            (TokenType::Comma, ","),
            (TokenType::Ident, "y"),
            (TokenType::RParen, ")"),
            (TokenType::LBrace, "{"),
            (TokenType::Ident, "x"),
            (TokenType::Plus, "+"),
            (TokenType::Ident, "y"),
            (TokenType::Semicolon, ";"),
            (TokenType::RBrace, "}"),
            (TokenType::Semicolon, ";"),
            (TokenType::Eof, ""),
        ];

        let mut lexer = Lexer::new(input);

        for (expected_type, expected_literal) in tests {
            let token = lexer.next_token();

            assert_eq!(token.token_type, expected_type);
            assert_eq!(token.literal, expected_literal);
        }
    }
}
