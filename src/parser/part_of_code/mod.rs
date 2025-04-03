
use crate::token::{Token, TokenName};
use std::fmt::Debug;

pub mod instructions_set;
pub mod instruction;
pub mod bool_expresion;
pub mod bool_atom;
pub mod expression;
pub mod term;
pub mod factor;
pub mod atom;

pub use bool_expresion::BoolExpresion;
pub use bool_atom::BoolAtom;
pub use instructions_set::InstructionSet;
pub use instruction::Instruction;
pub use expression::Expression;
pub use term::Term;
pub use factor::Factor;
pub use atom::{Atom, Identifer, Num, StringLiteral};


#[derive(Debug, Clone)]
pub struct SyntaxTreeNode {
    pub token: Token,
    _parent: Option<Box<SyntaxTreeNode>>,
    pub childs: Vec<Box<SyntaxTreeNode>>
}

impl SyntaxTreeNode {
    pub fn new(operator: Token, parent: Option<Box<SyntaxTreeNode>>, childs: Vec<Box<SyntaxTreeNode>>) -> Self {
        Self { token: operator, _parent: parent, childs }
    }
    pub fn new_leaf(token: Token, parent: Option<Box<SyntaxTreeNode>>) -> Self {
        Self::new(token, parent, Vec::new())
    }
}




pub trait PartOfCode {
    fn new(tokens: Vec<Token>) -> Self;
    fn parse(self) -> Result<SyntaxTreeNode, String>;
    fn get_tokens(&self) -> Vec<Token>;

    fn as_text(&self) -> String {
        let result = String::from(
            self
            .get_tokens()
            .iter()
            .map(|token| {
                token.snippet.clone()
            })
            .collect::<Vec<String>>()
            .join(" ")
        );
        result
    }
    fn from_part_of_code<T: PartOfCode>(other: &T) -> Self 
    where Self: Sized {
        Self::new(other.get_tokens())
    }
    fn into_part_of_code<T: PartOfCode>(&self) -> T 
    where Self: Sized {
        T::from_part_of_code(self)
    }
    fn insert_token(&mut self, index: usize, token: Token) {
        self.get_tokens().insert(index, token);
    }

    fn split_on_index<T, Y>(&self, index: usize) -> (T, Y) 
    where T: PartOfCode, Y: PartOfCode {
        let mut before: Vec<Token> = Vec::new();
        let mut after: Vec<Token> = Vec::new();
        let mut writing_to_before = true;
        for i in 0..self.get_tokens().len() {
            if i == index {
                writing_to_before = false
            } else if writing_to_before {
                before.push(self.get_tokens()[i].clone())
            } else {
                after.push(self.get_tokens()[i].clone())
            }
        }
        (T::new(before), Y::new(after))
    }
    fn split_on_first<T, Y>(&self, middle_token: Token) -> Option<(T, Y)> 
    where T: PartOfCode, Y: PartOfCode {
        let mut index_to_split: usize = 0;
        let mut flag = false;
        for (i, token) in self.get_tokens().iter().enumerate() {
            if *token == middle_token {
                index_to_split = i;
                flag = true;
                break
            }
        }
        if flag {
            Some(self.split_on_index(index_to_split))
        } else {
            None
        }
    }
    fn first_token(&self) -> Token {
        self.get_tokens()[0].clone()
    }
    fn last_token(&self) -> Option<Token> {
        let len = self.get_tokens().len();
        if len > 1 {
            Some(self.get_tokens()[len-1].clone())
        } else {
            None
        }
    }
    fn split_on_last<T, Y>(&self, middle_token: Token) -> Option<(T, Y)> 
    where T: PartOfCode, Y: PartOfCode {
        let mut index_to_split = 0usize;
        let mut flag = false;
        let mut ignoring_level: usize = 0;
        dbg!(&self.get_tokens());
        dbg!(&middle_token);
        for (i, token) in self.get_tokens().iter().enumerate() {
            if token.name == TokenName::LeftBracket {
                ignoring_level += 1
            } else if token.name == TokenName::RightBracket {
                ignoring_level -= 1
            }
            if ignoring_level == 0 && *token == middle_token {
                index_to_split = i;
                flag = true;
            }
        }
        if flag {
            Some(self.split_on_index(index_to_split))
        } else {
            None
        }
    }
    fn split_many<T>(&self, middle_token: Token) -> Vec<T> 
    where T: PartOfCode {
        let mut parts_as_tokens: Vec<Vec<Token>> = Vec::new();
        if self.get_tokens().is_empty() {
            return Vec::new()
        }
        parts_as_tokens.push(Vec::new());
        let mut ignoring_delimiters_level = 0usize;
        for token in self.get_tokens() {
            let token_name = token.name;
            if token == middle_token && ignoring_delimiters_level == 0 {
                parts_as_tokens.push(Vec::new())
            } else {
                let len = parts_as_tokens.len();
                parts_as_tokens[len-1].push(token)
            }
            if token_name == TokenName::LeftBrace || token_name == TokenName::LeftBracket {
                ignoring_delimiters_level += 1;
            } else if token_name == TokenName::RightBrace || token_name == TokenName::RightBracket {
                ignoring_delimiters_level -= 1;
            }
        }
        
        let mut parts = Vec::new();
        for part_tokens in parts_as_tokens {
            parts.push(T::new(part_tokens))
        }

        parts

    }
    fn without_first<T: PartOfCode>(&self) -> T {
        self.slice::<T>(1, self.get_tokens().len() as isize)
            .unwrap()
    }
    fn slice<T: PartOfCode>(&self, start: isize, end: isize) -> Result<T, String> {
        let len = self.get_tokens().len();
        let start: usize = if start >= 0 { start as usize } else { len - ((start * (-1)) as usize)};
        let end = if end >= 0 { end as usize } else { len - ((end * (-1)) as usize)};
        if start <= end && end <= self.get_tokens().len() {
            Ok(T::new(Vec::from(&self.get_tokens()[start..end])))
        } else {
            let len = self.get_tokens().len();
            Err(format!("Can`t slice [{start}..{end}] token list with length {len}"))
        }
    }
    fn split_on_first_of<T: PartOfCode, Y: PartOfCode>(&self, split_on_tokens: Vec<Token>) -> Option<((T, Y), Token)> {
        use TokenName::{LeftBracket, RightBracket};
        let mut index_to_split: Option<usize> = None;
        let mut splited_on_token: Option<Token> = None;
        let mut ignoring_level: usize = 0;
        for (i, token) in self.get_tokens().iter().enumerate() {
            if token.name == LeftBracket {
                ignoring_level += 1
            } else if token.name == RightBracket {
                ignoring_level -= 1
            }
            if ignoring_level == 0 && split_on_tokens.iter().any(|e| e == token) {
                splited_on_token = Some(token.clone());
                index_to_split = Some(i);
                break
            }
        }
        if let Some(index) = index_to_split {
            Some((self.split_on_index::<T, Y>(index), splited_on_token.unwrap()))
        } else {
            None
        }
    }
    fn split_on_last_of<T: PartOfCode, Y: PartOfCode>(&self, split_on_tokens: Vec<Token>) -> Option<((T, Y), Token)> {
        let mut index_to_split: Option<usize> = None;
        let mut splited_on_token: Option<Token> = None;
        let mut ignoring_level: usize = 0;
        for (i, token) in self.get_tokens().iter().enumerate() {
            if token.name == TokenName::LeftBracket {
                ignoring_level += 1
            } else if token.name == TokenName::RightBracket {
                ignoring_level -= 1
            }
            if ignoring_level == 0 && split_on_tokens.iter().any(|e| e == token) {
                splited_on_token = Some(token.clone());
                index_to_split = Some(i);
            }
        }
        if let Some(index) = index_to_split {
            Some((self.split_on_index::<T, Y>(index), splited_on_token.unwrap()))
        } else {
            None
        }
    }
    fn split_with_ignoring_braces<T, Y>(&self, split_on: Token) -> Option<(T, Y)>
    where T: PartOfCode, Y: PartOfCode {
        use TokenName::*;
        let mut before_tokens: Vec<Token> = Vec::new();
        let mut after_tokens: Vec<Token> = Vec::new();
        let mut flag = false;
        let mut ignoring_level = 0usize;
        let mut writing_to_before = true;
        for token in self.get_tokens() {
            let cond = token == split_on && ignoring_level == 0;
            if cond {
                flag = true;
                writing_to_before = false;
            } else if token.name == LeftBrace {
                ignoring_level += 1
            } else if token.name == RightBrace {
                ignoring_level -= 1
            }
            if !cond {
                if writing_to_before {
                    before_tokens.push(token)
                } else {
                    after_tokens.push(token)
                }
            }
        }
        if flag {
            Some((
                T::new(before_tokens),
                Y::new(after_tokens)
            ))
        } else {
            None
        }
    }
}

trait PriorityPart<GreaterPriorityPart: PartOfCode> {
    fn parse_expr(self, operators: Vec<Token>, left_associated: bool) -> Result<SyntaxTreeNode, String>
    where Self: Sized + PartOfCode + Debug {
        // вернет либо ноду, созданную следующим в иерархии, 
        // либо ноду с оператором в узле и двумя операндами, 
        // один из которых - данный тип ( слева ), а другой - следующий в иерархии (G)

        let splited = if left_associated {
            self.split_on_last_of::<NotNonTerminal, NotNonTerminal>(operators)
        } else {
            self.split_on_first_of::<NotNonTerminal, NotNonTerminal>(operators)
        };
        if let Some((parts, operator)) = splited {
            let (left, right) = parts;
            if left_associated {
                Ok(SyntaxTreeNode::new(
                    operator,
                    None,
                    vec![
                        Box::new(left.into_part_of_code::<Self>().parse()?),
                        Box::new(right.into_part_of_code::<GreaterPriorityPart>().parse()?)
                    ]
                ))
            } else {
                Ok(SyntaxTreeNode::new(
                    operator,
                    None,
                    vec![
                        Box::new(left.into_part_of_code::<GreaterPriorityPart>().parse()?),
                        Box::new(right.into_part_of_code::<Self>().parse()?)
                    ]
                ))
            }
        } else {
            self.into_part_of_code::<GreaterPriorityPart>().parse()
        }
    }
}



pub struct NotNonTerminal {
    tokens: Vec<Token>
}

impl PartOfCode for NotNonTerminal {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }

    fn parse(self) -> Result<SyntaxTreeNode, String> {
        panic!() // not parsable
    }

    fn get_tokens(&self) -> Vec<Token> {
        self.tokens.clone()
    }
}

