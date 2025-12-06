

use crate::token::Token;
use crate::token::all_tokens::TokenName;
use crate::exception::compile_syntax_error;
use super::{
    PartOfCode, 
    SyntaxTreeNode, 
    NotNonTerminal, 
    InstructionSet, 
    Expression, 
    Identifer, 
    BoolExpresion
};

#[derive(PartialEq, Debug)]
pub struct Instruction {
    tokens: Vec<Token>
}


impl PartOfCode for Instruction {
    fn new(tokens: Vec<Token>) ->  Self {
        Instruction { tokens }
    }
    fn get_tokens(&self) -> Vec<Token> { self.tokens.clone() }

    fn parse(self) -> Result<SyntaxTreeNode, String> {
        use TokenName::*;
        if self.get_tokens().is_empty() {
            return Err(crate::exception::compile_lexical_error("пустой код"))
        }
        match self.first_token().name {
            TokenName::Declare => { // declare 
                if let Some((left_assign, right)) 
                = self.without_first::<NotNonTerminal>().split_on_first::<NotNonTerminal, NotNonTerminal>(Token::new_without_attribute(TokenName::Assign)) {
                    if left_assign.get_tokens().len() == 1 {
                        Ok(SyntaxTreeNode::new(
                            Token::new_without_attribute(TokenName::Assign),
                            None,
                            vec![
                                Box::new(Identifer::new(vec![left_assign.get_tokens()[0].clone()]).parse()?),
                                Box::new(right.into_part_of_code::<Expression>().parse()?)
                                ]
                        ))
                    } else if left_assign.without_first::<NotNonTerminal>().first_token().name == LeftBracket && left_assign.last_token().unwrap().name == RightBracket {
                        let func_name = left_assign.first_token();
                        let vars = left_assign
                            .slice::<NotNonTerminal>(2, -1)
                            .unwrap()
                            .split_many::<Identifer>(Token::new_without_attribute(Comma));
                        let mut vars_nodes: Vec<Box<SyntaxTreeNode>> = Vec::new();
                        for var in vars {
                            vars_nodes.push(Box::new(var.parse()?))
                        }
                        Ok(SyntaxTreeNode::new(
                            Token::new_without_attribute(Assign),
                            None,
                            vec![
                                Box::new(SyntaxTreeNode::new(
                                    func_name.clone(),
                                    None,
                                    vars_nodes
                                )),
                                Box::new(right.into_part_of_code::<Instruction>().parse()?)
                            ]
                        ))
                    } else {
                        
                        Err(compile_syntax_error("Ожидается имя переменной после 'пусть'")) // syntax error: expected variable name after TokenName::Declare
                    }
                } else {
                    Err(compile_syntax_error("Ожидается '=' после 'пусть'")) // syntax error: declare instruction without assign operator '='
                }
            },
            TokenName::Id => { // assign
                if let Some((left_unchecked, right)) = self.split_on_first::<NotNonTerminal, Expression>(Token::new_without_attribute(Assign)) {
                    if left_unchecked.get_tokens().len() > 1 {
                        return Err(compile_syntax_error("Присваивать значение можно только переменной. Для объявления функции используйте 'пусть'"))
                    }
                    
                    let left = left_unchecked.into_part_of_code::<Identifer>();
                    
                    Ok(SyntaxTreeNode::new(
                        Token::new_without_attribute(Assign),
                        None,
                        vec![
                            Box::new(left.parse()?),
                            Box::new(right.parse()?)
                        ]
                    ))
                } else {
                    self.into_part_of_code::<Expression>().parse()
                }
            },
            TokenName::If => { // if statement
                if let Some((bool_expr, left))
                = self.without_first::<NotNonTerminal>().split_on_first::<BoolExpresion, NotNonTerminal>(Token::new_without_attribute(Then)) {
                    if let Some((if_stmt, else_stmt)) 
                    = left.split_with_ignoring_braces::<Instruction, Instruction>(Token::new_without_attribute(Else)) {
                        Ok(SyntaxTreeNode::new(
                            Token::new_without_attribute(If),
                            None,
                            vec![
                                Box::new(bool_expr.parse()?),
                                Box::new(if_stmt.parse()?),
                                Box::new(else_stmt.parse()?)
                            ]
                        ))
                    } else {
                        let stmt = Instruction::new(left.get_tokens());
                        Ok(SyntaxTreeNode::new(
                            Token::new_without_attribute(If),
                            None,
                            vec![
                                Box::new(bool_expr.parse()?),
                                Box::new(stmt.parse()?),
                            ]
                        ))
                    }
                } else {
                    Err(compile_syntax_error("Не найдено 'тогда' после 'если'"))
                }
            },
            TokenName::Repeat => { // cycle 
                if let Some((expr, instr)) 
                = self.without_first::<NotNonTerminal>().split_on_first::<Expression, Instruction>(Token::new_without_attribute(Times)) {
                    Ok(SyntaxTreeNode::new(
                        Token::new_without_attribute(Repeat),
                        None,
                        vec![
                            Box::new(expr.parse()?),
                            Box::new(instr.parse()?)
                        ]
                    ))
                } else {
                    Err(compile_syntax_error("Ожидается слово 'раз' при объявлении цикла")) // syntax error: missing 'times' in cycle
                }
            },
            TokenName::Print => { // print
                use super::StringLiteral;   
                let expr_or_string: NotNonTerminal = self.without_first();
                if expr_or_string.get_tokens().len() == 1 && expr_or_string.first_token().name == TokenName::StringLiteral {
                    Ok(SyntaxTreeNode::new(
                        Token::new_without_attribute(Print),
                        None,
                        vec![
                            Box::new(expr_or_string.into_part_of_code::<StringLiteral>().parse()?)
                        ]
                    ))
                }
                else {
                    Ok(SyntaxTreeNode::new(
                        Token::new_without_attribute(Print),
                        None,
                        vec![
                            Box::new(expr_or_string.into_part_of_code::<Expression>().parse()?)
                        ]
                    ))
                }
            },
            TokenName::Input => { //input 
                use super::StringLiteral;
                let tokens = self.without_first::<NotNonTerminal>();
                if let Some((var, prompt)) 
                = tokens.split_on_first::<Identifer, StringLiteral>(Token::new_without_attribute(Comma)) {
                    Ok(SyntaxTreeNode::new(
                        Token::new_without_attribute(Input),
                        None,
                        vec![
                            Box::new(var.parse()?),
                            Box::new(prompt.parse()?)
                        ]
                    ))
                } else {
                    Ok(SyntaxTreeNode::new(
                        Token::new_without_attribute(Input),
                        None,
                        vec![
                            Box::new(Identifer::new(tokens.get_tokens()).parse()?)
                        ]
                    ))
                }
            },
            TokenName::LeftBrace => { // instructions_as_tokens set
                if self.last_token().unwrap().name == RightBrace {
                    self.slice::<InstructionSet>(1, -1).unwrap().parse()
                } else {
                    Err(compile_syntax_error("Отсутствует закрывающая скобка для '{'")) // syntax error: '{' block missing '}'
                }
            }

            TokenName::Break => {
                if self.tokens.len() == 1 {
                    Ok(SyntaxTreeNode::new_leaf(Token::new_without_attribute(TokenName::Break), None))
                } else {
                    Err(compile_syntax_error("'прервать' должно быть одиночной инструкцией"))
                }
            },

            TokenName::Return => {
                Ok(SyntaxTreeNode::new(
                    Token::new_without_attribute(TokenName::Return), 
                    None,
                    vec![Box::new(
                        self.without_first::<Expression>()
                            .parse()?
                    )]
                ))
            },
    
            _ => { self.into_part_of_code::<Expression>().parse() } // syntax error: unexpected token in begin of instruction
        }
    }


}






