
use super::{PartOfCode, SyntaxTreeNode, BoolAtom};
use crate::token::{Token, TokenName};

pub struct BoolExpresion {
    tokens: Vec<Token>
}

impl PartOfCode for BoolExpresion {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }

    fn parse(self) -> Result<SyntaxTreeNode, String> {
        use TokenName::{Not, And, Or};
        if self.first_token().name == Not {
            Ok(SyntaxTreeNode::new(
                Token::new_without_attribute(Not),
                None,
                vec![Box::new(self.without_first::<BoolExpresion>().parse()?)]
            ))
        } else {
            if let Some(((left_atom, right_expr), splited_on)) 
            = self.split_on_first_of::<BoolAtom, BoolExpresion>(vec![
                Token::new_without_attribute(And),
                Token::new_without_attribute(Or)
            ]) {
                Ok(SyntaxTreeNode::new(
                    splited_on, 
                    None, 
                    vec![
                        Box::new(left_atom.parse()?), 
                        Box::new(right_expr.parse()?)
                    ]
                ))
            } else {
                BoolAtom::new(self.get_tokens()).parse()
            }
        }
    }

    fn get_tokens(&self) -> Vec<Token> {
        self.tokens.clone()
    }
}
