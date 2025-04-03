
use crate::token::{Token, TokenName};
use super::{Factor, PartOfCode, SyntaxTreeNode, PriorityPart};

#[derive(Debug)]
pub struct Term {
    tokens: Vec<Token>
}


impl PriorityPart<Factor> for Term {}

impl PartOfCode for Term {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }

    fn get_tokens(&self) -> Vec<Token> {
        self.tokens.clone()
    }

    fn parse(self) -> Result<SyntaxTreeNode, String> {

        use TokenName::*;
        
        self.parse_expr(vec![
            Token::new_without_attribute(MathMultiplication), 
            Token::new_without_attribute(MathDivision)
        ], true)
    }

}

