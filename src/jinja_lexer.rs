#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenType {
    Eof,
    Text,
    NumericLiteral,
    StringLiteral,
    Identifier,
    Equals,
    OpenParen,
    CloseParen,
    OpenStatement,
    CloseStatement,
    OpenExpression,
    CloseExpression,
    OpenSquareBracket,
    CloseSquareBracket,
    OpenCurlyBracket,
    CloseCurlyBracket,
    Comma,
    Dot,
    Colon,
    Pipe,
    CallOperator,
    AddOperator,
    MulOperator,
    ComparisonOperator,
    LogicalAnd,
    LogicalOr,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub text: String,
    pub line: usize,
    pub col: usize,
}

impl Token {
    pub fn new(token_type: TokenType, text: String) -> Self {
        Self {
            token_type,
            text,
            line: 0,
            col: 0,
        }
    }
    
    pub fn with_position(mut self, line: usize, col: usize) -> Self {
        self.line = line;
        self.col = col;
        self
    }
}

pub struct Lexer {
    input: String,
    pos: usize,
    line: usize,
    col: usize,
}

impl Lexer {
    pub fn new(input: String) -> Self {
        Self {
            input,
            pos: 0,
            line: 0,
            col: 0,
        }
    }
    
    pub fn next_token(&mut self) -> Token {
        if self.pos >= self.input.len() {
            return Token::new(TokenType::Eof, String::new());
        }
        
        let ch = self.input[self.pos..].chars().next().unwrap();
        
        match ch {
            ' ' | '\t' | '\n' | '\r' => {
                self.pos += 1;
                self.col += 1;
                if ch == '\n' {
                    self.line += 1;
                    self.col = 0;
                }
                self.next_token()
            }
            '=' => {
                self.pos += 1;
                Token::new(TokenType::Equals, "=".to_string()).with_position(self.line, self.col)
            }
            '(' => {
                self.pos += 1;
                Token::new(TokenType::OpenParen, "(".to_string()).with_position(self.line, self.col)
            }
            ')' => {
                self.pos += 1;
                Token::new(TokenType::CloseParen, ")".to_string()).with_position(self.line, self.col)
            }
            '{' => {
                self.pos += 1;
                Token::new(TokenType::OpenCurlyBracket, "{".to_string()).with_position(self.line, self.col)
            }
            '}' => {
                self.pos += 1;
                Token::new(TokenType::CloseCurlyBracket, "}".to_string()).with_position(self.line, self.col)
            }
            '[' => {
                self.pos += 1;
                Token::new(TokenType::OpenSquareBracket, "[".to_string()).with_position(self.line, self.col)
            }
            ']' => {
                self.pos += 1;
                Token::new(TokenType::CloseSquareBracket, "]".to_string()).with_position(self.line, self.col)
            }
            ',' => {
                self.pos += 1;
                Token::new(TokenType::Comma, ",".to_string()).with_position(self.line, self.col)
            }
            '.' => {
                self.pos += 1;
                Token::new(TokenType::Dot, ".".to_string()).with_position(self.line, self.col)
            }
            ':' => {
                self.pos += 1;
                Token::new(TokenType::Colon, ":".to_string()).with_position(self.line, self.col)
            }
            '|' => {
                self.pos += 1;
                Token::new(TokenType::Pipe, "|".to_string()).with_position(self.line, self.col)
            }
            _ => {
                let start = self.pos;
                while self.pos < self.input.len() {
                    let c = self.input[self.pos..].chars().next().unwrap();
                    if c.is_whitespace() || "=(){}[].,:|".contains(c) {
                        break;
                    }
                    self.pos += 1;
                }
                let text = self.input[start..self.pos].to_string();
                
                let token_type = if text.chars().all(|c| c.is_numeric() || c == '.') {
                    TokenType::NumericLiteral
                } else if text.starts_with('"') || text.starts_with('\'') {
                    TokenType::StringLiteral
                } else {
                    TokenType::Identifier
                };
                
                Token::new(token_type, text).with_position(self.line, self.col)
            }
        }
    }
    
    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        loop {
            let token = self.next_token();
            if token.token_type == TokenType::Eof {
                tokens.push(token);
                break;
            }
            tokens.push(token);
        }
        tokens
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lexer_empty() {
        let mut lexer = Lexer::new("".to_string());
        let token = lexer.next_token();
        assert_eq!(token.token_type, TokenType::Eof);
    }

    #[test]
    fn test_lexer_identifier() {
        let mut lexer = Lexer::new("hello".to_string());
        let token = lexer.next_token();
        assert_eq!(token.token_type, TokenType::Identifier);
        assert_eq!(token.text, "hello");
    }

    #[test]
    fn test_lexer_punctuation() {
        let mut lexer = Lexer::new("()".to_string());
        let t1 = lexer.next_token();
        let t2 = lexer.next_token();
        assert_eq!(t1.token_type, TokenType::OpenParen);
        assert_eq!(t2.token_type, TokenType::CloseParen);
    }

    #[test]
    fn test_lexer_tokenize() {
        let mut lexer = Lexer::new("hello world".to_string());
        let tokens = lexer.tokenize();
        assert_eq!(tokens.len(), 3);
    }
}