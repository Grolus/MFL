

use crate::token::{Token,TokenName};
use super::{PartOfCode, SyntaxTreeNode, Term, PriorityPart};

#[derive(Debug)]
pub struct Expression {
    tokens: Vec<Token>
}

impl PriorityPart<Term> for Expression {}

impl PartOfCode for Expression {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }
    fn get_tokens(&self) -> Vec<Token> {
        self.tokens.clone()
    }
    fn parse(self) -> Result<SyntaxTreeNode, String> {
        use TokenName::*;
        if self.first_token().name == MathPlus || self.first_token().name == MathMinus {
            let mut tokens = self.get_tokens().clone();
            tokens.insert(0, Token::new_num(0.0));
            Expression::new(tokens).parse()
        } else {
            self.parse_expr(vec![
                Token::new_without_attribute(MathPlus), 
                Token::new_without_attribute(MathMinus)
            ], true)
        }
    }
}
