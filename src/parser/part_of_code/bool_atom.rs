use super::{PartOfCode, SyntaxTreeNode, BoolExpresion, Atom};
use crate::token::{Token, TokenName, ComparisonTokenAttribute};
use crate::exception::compile_syntax_error;
pub struct BoolAtom {
    tokens: Vec<Token>
}

impl PartOfCode for BoolAtom {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }

    fn parse(self) -> Result<SyntaxTreeNode, String> {
        use TokenName::{True, False, LeftBracket, RightBracket};
        use ComparisonTokenAttribute::*;

        if self.get_tokens().len() == 1 {
            match self.first_token().name {
                True => Ok(SyntaxTreeNode::new_leaf(Token::new_without_attribute(True), None)),
                False => Ok(SyntaxTreeNode::new_leaf(Token::new_without_attribute(False), None)),
                _ => Err(compile_syntax_error("используйте 'истина' или 'ложь' для логических примитивов")) // syntax error
            }
        } else if self.first_token().name == LeftBracket && self.last_token().unwrap().name == RightBracket {
            let bool_expresion = self.slice::<BoolExpresion>(1, -1).unwrap();
            bool_expresion.parse()
        } else {
            if let Some(((left_atom, right_atom), splited_on)) = self.split_on_first_of::<Atom, Atom>(vec![
                Token::new_comparison(LT),
                Token::new_comparison(LE),
                Token::new_comparison(GT),
                Token::new_comparison(GE),
                Token::new_comparison(EQ),
                Token::new_comparison(NE)
            ]) {
                Ok(SyntaxTreeNode::new(
                    splited_on,
                    None,
                    vec![
                        Box::new(left_atom.parse()?),
                        Box::new(right_atom.parse()?)
                    ]
                ))
            } else {
                Err(compile_syntax_error(&format!("Не найдено оператора сравнения в выражении '{}'", self.as_text()))) // syntax error: not finded comparison operator in boolean expresion
            }
        }
    }

    fn get_tokens(&self) -> Vec<Token> {
        self.tokens.clone()
    }
}
