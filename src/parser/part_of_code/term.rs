
use crate::token::{Token, TokenName};
use super::{PartOfCode, SyntaxTreeNode, Factor};

#[derive(Debug)]
pub struct Term {
    tokens: Vec<Token>
}

impl PartOfCode for Term {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }

    fn get_tokens(&self) -> Vec<Token> {
        self.tokens.clone()
    }

    fn parse(self) -> SyntaxTreeNode {

        use TokenName::*;
        
        let mut split_on: Option<Token> = None;
        for token in self.get_tokens().iter().rev() {
            if token.name == MathMultiplication || token.name == MathDivision {
                split_on = Some(token.clone())
            }
        }
        let parts: (Term, Factor) = if let Some(token_to_split_on) = &split_on {
            self.split_on_last(token_to_split_on.clone()).unwrap()
        } else {
            (Term::new(Vec::new()), Factor::new(self.get_tokens()))
        };
        
        if parts.0.get_tokens().is_empty() { // expr is term
            parts.1.parse()
        } else { // expr is {expr OP term}
            let child1: SyntaxTreeNode = parts.0.parse();
            let child2: SyntaxTreeNode = parts.1.parse();

            SyntaxTreeNode::new(
                split_on.unwrap(),
                None, 
                vec![Box::new(child1), Box::new(child2)]
            )
        }
    }

}

