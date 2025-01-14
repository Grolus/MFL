

use crate::token::{Token,TokenName};
use super::{PartOfCode, SyntaxTreeNode, Term};

#[derive(Debug)]
pub struct Expression {
    tokens: Vec<Token>
}

impl PartOfCode for Expression {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }
    fn get_tokens(&self) -> Vec<Token> {
        self.tokens.clone()
    }
    fn parse(self) -> SyntaxTreeNode {
        use TokenName::*;
        
        let (parts, split_on): ((Expression, Term), Token) = self.split_on_last_of(
                vec![
                    Token::new_without_attribute(MathPlus),
                    Token::new_without_attribute(MathMinus)
                ]).unwrap_or((
                    (Expression::new(Vec::new()), Term::new(self.get_tokens())), 
                    Token::new_without_attribute(MathPlus)
                ));
        if parts.0.get_tokens().is_empty() { // expr is term
            parts.1.parse()
        } else { // expr is {expr OP term}
            let child1: SyntaxTreeNode = parts.0.parse();
            let child2: SyntaxTreeNode = parts.1.parse();

            SyntaxTreeNode::new(
                split_on,
                None, 
                vec![Box::new(child1), Box::new(child2)]
            )
        }

    }
}
