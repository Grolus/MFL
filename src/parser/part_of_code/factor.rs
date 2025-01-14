
use crate::token::{Token, TokenName};
use super::{PartOfCode, SyntaxTreeNode, Atom};

#[derive(Debug)]
pub struct Factor {
    tokens: Vec<Token>
}

impl PartOfCode for Factor {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }

    fn parse(self) -> SyntaxTreeNode {
        if let Some(parts) = 
            self.split_on_last::<Factor, Atom>(Token::new_without_attribute(TokenName::MathPower)) {
                SyntaxTreeNode::new(
                    Token::new_without_attribute(TokenName::MathPower),
                    None,
                    vec![Box::new(parts.0.parse()), Box::new(parts.1.parse())]
                )
        } else {
            Atom::new(self.get_tokens()).parse()
        }
    }

    fn get_tokens(&self) -> Vec<Token> {
        self.tokens.clone()
    }
}

