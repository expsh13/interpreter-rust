#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenType {
    Illegal,
    Eof,

    Ident,
    Int,

    Assign,
    Plus,
    Semicolon,

    Comma,
    LParen,
    RParen,
    LBrace,
    RBrace,

    Function,
    Let,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub token_type: TokenType,
    pub literal: String,
}

impl Token {
    pub fn new(token_type: TokenType, literal: impl Into<String>) -> Self {
        Self {
            token_type,
            literal: literal.into(),
        }
    }
}

// 受け取った文字がキーワードか識別しか
pub fn lookup_ident(ident: &str) -> TokenType {
    match ident {
        "fn" => TokenType::Function,
        "let" => TokenType::Let,
        _ => TokenType::Ident,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_ident_returns_keyword_token_type() {
        assert_eq!(lookup_ident("let"), TokenType::Let);
    }

    #[test]
    fn lookup_ident_returns_ident_for_user_defined_names() {
        assert_eq!(lookup_ident("five"), TokenType::Ident);
    }
}
