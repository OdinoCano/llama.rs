use std::string::String;
use crate::jinja_templates::value::Value;

#[derive(Debug, Clone)]
pub enum ASTNode {
    Text(String),
    Variable(String),
    Block { name: String, body: Vec<ASTNode> },
    For { var: String, iter: Box<ASTNode>, body: Vec<ASTNode> },
    If { condition: Box<ASTNode>, body: Vec<ASTNode>, else_body: Vec<ASTNode> },
    Call { name: String, args: Vec<ASTNode> },
    Set { name: String, value: Box<ASTNode> },
    Include(String),
    Extend(String),
    Import(String),
}

pub struct Parser {
    pos: usize,
    input: String,
    tokens: Vec<Token>,
    token_pos: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Text(String),
    VarOpen,
    VarClose,
    BlockOpen,
    BlockClose,
    BlockName(String),
    EndBlock,
    For,
    EndFor,
    If,
    Else,
    EndIf,
    Set,
    Include(String),
    Extend(String),
    Import(String),
    Identifier(String),
    Operator(String),
    LParen,
    RParen,
    Comma,
    Pipe,
    Dot,
    String(String),
    Number(String),
    Eof,
}

fn starts_with_at(s: &str, prefix: &str, pos: usize) -> bool {
    s[pos..].starts_with(prefix)
}

impl Parser {
    pub fn new(input: String) -> Self {
        Parser {
            pos: 0,
            input,
            tokens: vec![],
            token_pos: 0,
        }
    }

    pub fn tokenize(&mut self) {
        while self.pos < self.input.len() {
            if starts_with_at(&self.input, "{{", self.pos) {
                self.tokens.push(Token::VarOpen);
                self.pos += 2;
            } else if starts_with_at(&self.input, "}}", self.pos) {
                self.tokens.push(Token::VarClose);
                self.pos += 2;
            } else if starts_with_at(&self.input, "{%", self.pos) {
                self.tokens.push(Token::BlockOpen);
                self.pos += 2;
            } else if starts_with_at(&self.input, "%}", self.pos) {
                self.tokens.push(Token::BlockClose);
                self.pos += 2;
            } else {
                let start = self.pos;
                while self.pos < self.input.len() {
                    if starts_with_at(&self.input, "{{", self.pos)
                        || starts_with_at(&self.input, "}}", self.pos)
                        || starts_with_at(&self.input, "{%", self.pos)
                        || starts_with_at(&self.input, "%}", self.pos) {
                        break;
                    }
                    self.pos += 1;
                }
                if self.pos > start {
                    self.tokens.push(Token::Text(self.input[start..self.pos].to_string()));
                }
            }
        }
        self.tokens.push(Token::Eof);
    }

    pub fn parse(&mut self) -> Result<Vec<ASTNode>, String> {
        self.tokenize();
        self.token_pos = 0;
        self.parse_template()
    }

    fn parse_template(&mut self) -> Result<Vec<ASTNode>, String> {
        let mut nodes = vec![];
        while !self.is_at_end() {
            if let Some(token) = self.current() {
                match token {
                    Token::Text(text) => {
                        if !text.is_empty() {
                            nodes.push(ASTNode::Text(text.clone()));
                        }
                        self.advance();
                    }
                    Token::VarOpen => {
                        self.advance();
                        let expr = self.parse_expression()?;
                        if let Some(Token::VarClose) = self.current() {
                            self.advance();
                            nodes.push(ASTNode::Variable(expr));
                        } else {
                            return Err("Expected }}".to_string());
                        }
                    }
                    Token::BlockOpen => {
                        self.advance();
                        nodes.extend(self.parse_block()?);
                    }
                    _ => {
                        self.advance();
                    }
                }
            }
        }
        Ok(nodes)
    }

    fn parse_block(&mut self) -> Result<Vec<ASTNode>, String> {
        let mut nodes = vec![];
        match self.current().cloned() {
            Some(Token::Identifier(name)) => {
                self.advance();
                match name.as_str() {
                    "if" => {
                        let condition = self.parse_expression()?;
                        self.expect(Token::BlockClose)?;
                        let body = self.parse_template()?;
                        let else_body = if let Some(Token::Identifier(s)) = self.current() {
                            if s == "else" {
                                self.advance();
                                self.expect(Token::BlockClose)?;
                                self.parse_template()?
                            } else {
                                vec![]
                            }
                        } else {
                            vec![]
                        };
                        if let Some(Token::Identifier(e)) = self.current() {
                            if e == "endif" {
                                self.advance();
                                self.expect(Token::BlockClose)?;
                            }
                        }
                        nodes.push(ASTNode::If {
                            condition: Box::new(ASTNode::Variable(condition)),
                            body,
                            else_body,
                        });
                    }
                    "for" => {
                        let var = if let Some(Token::Identifier(i)) = self.current() {
                            let v = i.clone();
                            self.advance();
                            self.expect(Token::Identifier("in".to_string()))?;
                            v
                        } else {
                            return Err("Expected variable in for loop".to_string());
                        };
                        let iter = self.parse_expression()?;
                        self.expect(Token::BlockClose)?;
                        let body = self.parse_template()?;
                        if let Some(Token::Identifier(e)) = self.current() {
                            if e == "endfor" {
                                self.advance();
                                self.expect(Token::BlockClose)?;
                            }
                        }
                        nodes.push(ASTNode::For {
                            var,
                            iter: Box::new(ASTNode::Variable(iter)),
                            body,
                        });
                    }
                    "set" => {
                        let name = if let Some(Token::Identifier(i)) = self.current() {
                            let v = i.clone();
                            self.advance();
                            v
                        } else {
                            return Err("Expected variable name".to_string());
                        };
                        self.expect(Token::Operator("=".to_string()))?;
                        let value = self.parse_expression()?;
                        self.expect(Token::BlockClose)?;
                        nodes.push(ASTNode::Set {
                            name,
                            value: Box::new(ASTNode::Variable(value)),
                        });
                    }
                    "include" => {
                        let path = if let Some(Token::String(s)) = self.current() {
                            let v = s.clone();
                            self.advance();
                            v
                        } else {
                            return Err("Expected string".to_string());
                        };
                        self.expect(Token::BlockClose)?;
                        nodes.push(ASTNode::Include(path));
                    }
                    "endblock" | "endfor" | "endif" => {
                        self.advance();
                        self.expect(Token::BlockClose)?;
                    }
                    _ => {
                        return Err(format!("Unknown block: {}", name));
                    }
                }
            }
            _ => {}
        }
        Ok(nodes)
    }

    fn parse_expression(&mut self) -> Result<String, String> {
        // Clone token to avoid holding an immutable borrow while calling advance() (mutable).
        match self.current().cloned() {
            Some(Token::Identifier(id)) => {
                self.advance();
                if let Some(Token::Dot) = self.current() {
                    self.advance();
                    if let Some(Token::Identifier(field)) = self.current().cloned() {
                        self.advance();
                        return Ok(format!("{}.{}", id, field));
                    }
                }
                Ok(id)
            }
            Some(Token::String(s)) => {
                self.advance();
                Ok(format!("\"{}\"", s))
            }
            Some(Token::Number(n)) => {
                self.advance();
                Ok(n)
            }
            _ => Ok(String::new()),
        }
    }

    fn current(&self) -> Option<&Token> {
        self.tokens.get(self.token_pos)
    }

    fn advance(&mut self) -> Option<Token> {
        if !self.is_at_end() {
            self.token_pos += 1;
        }
        self.previous()
    }

    fn previous(&self) -> Option<Token> {
        if self.token_pos > 0 {
            self.tokens.get(self.token_pos - 1).cloned()
        } else {
            None
        }
    }

    fn is_at_end(&self) -> bool {
        matches!(self.current(), Some(Token::Eof))
    }

    fn expect(&mut self, token: Token) -> Result<(), String> {
        if let Some(current) = self.current() {
            if std::mem::discriminant(current) == std::mem::discriminant(&token) {
                self.advance();
                Ok(())
            } else {
                Err(format!("Expected {:?}", token))
            }
        } else {
            Err("Unexpected end of input".to_string())
        }
    }
}

pub fn parse_template(input: &str) -> Result<Vec<ASTNode>, String> {
    let mut parser = Parser::new(input.to_string());
    parser.parse()
}