
use crate::token::{Token, TokenName};
use super::{PartOfCode, SyntaxTreeNode, Atom, PriorityPart};

#[derive(Debug)]
pub struct Factor {
    tokens: Vec<Token>
}

impl PriorityPart<Atom> for Factor {}

impl PartOfCode for Factor {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }

    fn parse(self) -> Result<SyntaxTreeNode, String> {
        
        self.parse_expr(vec![Token::new_without_attribute(TokenName::MathPower)], false)
    }

    fn get_tokens(&self) -> Vec<Token> {
        self.tokens.clone()
    }
}

