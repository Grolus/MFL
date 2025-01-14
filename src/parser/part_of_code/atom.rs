
use crate::token::{Token, TokenName};
use super::{PartOfCode, SyntaxTreeNode, Expression, NotNonTerminal};

#[derive(Debug)]
pub struct Atom {
    tokens: Vec<Token>
}

impl Atom {
    pub fn is_atomy(&self) -> bool {
        self.tokens.len() == 1
    }
    pub fn is_id(&self) -> bool {
        self.is_atomy() && self.tokens[0].name == TokenName::Id
    }
    pub fn is_num(&self) -> bool {
        self.is_atomy() && !self.is_id()
    }
}

impl PartOfCode for Atom {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }

    fn parse(self) -> SyntaxTreeNode {
        use TokenName::{LeftBracket, RightBracket};
        if self.first_token().name == TokenName::Id && self.get_tokens().len() > 2 && 
            self.get_tokens()[1].name == TokenName::LeftBracket  && self.last_token().unwrap().name == TokenName::RightBracket { // function calling
                let func_name = self.first_token();
                let args: Vec<Expression> = self
                    .slice::<NotNonTerminal>(2, -1)
                    .unwrap()
                    .split_many(Token::new_without_attribute(TokenName::Comma));
                
                let mut args_nodes: Vec<Box<SyntaxTreeNode>> = Vec::new();
                for arg in args {
                    args_nodes.push(Box::new(arg.parse()))
                }
                return SyntaxTreeNode::new(
                    func_name,
                    None,
                    args_nodes
                )
        }
        if self.first_token().name == LeftBracket && 
            self.last_token().unwrap().name == RightBracket {
            Expression::new(self.get_tokens()).parse()
        } else if self.get_tokens().len() == 1 {
            match self.first_token().name {
                TokenName::Id => Identifer::new(vec![self.first_token()]).parse(),
                TokenName::Number => Num::new(vec![self.first_token()]).parse(),
                _ => panic!() // syntax error
            }
        } else {
            dbg!(self);
            panic!() // syntax error
        }
    }
    fn get_tokens(&self) -> Vec<Token> {
        self.tokens.clone()
    }
}

pub struct Identifer {
    token: Token
}

impl PartOfCode for Identifer {
    fn new(tokens: Vec<Token>) -> Self {
        if tokens.len() > 1 {
            panic!()
        }
        Self { token: tokens[0].clone() }
    }

    fn parse(self) -> SyntaxTreeNode {
        SyntaxTreeNode::new(self.token, None, Vec::new())
    }

    fn get_tokens(&self) -> Vec<Token> {
        vec![self.token.clone()]
    }
}


pub struct Num {
    token: Token
}

impl PartOfCode for Num {
    fn new(tokens: Vec<Token>) -> Self {
        if tokens.len() > 1 {
            panic!()
        }
        Self { token: tokens[0].clone() }
    }

    fn parse(self) -> SyntaxTreeNode {
        
        SyntaxTreeNode::new(self.token, None, Vec::new())
    }

    fn get_tokens(&self) -> Vec<Token> {
        vec![self.token.clone()]
    }
}


pub struct StringLiteral {
    token: Token
}

impl PartOfCode for StringLiteral {
    fn new(tokens: Vec<Token>) -> Self {
        if tokens.len() > 1 {
            panic!()
        }
        Self { token: tokens[0].clone() }
    }

    fn parse(self) -> SyntaxTreeNode {
        SyntaxTreeNode::new(self.token, None, Vec::new())
    }

    fn get_tokens(&self) -> Vec<Token> {
        vec![self.token.clone()]
    }
}

