
use core::panic;
use std::collections::HashMap;
use std::cell::RefCell;

use crate::parser::part_of_code::SyntaxTreeNode;
use crate::token::{TokenName, TokenAttribute, ComparisonTokenAttribute};


pub type VarsTable = HashMap<String, VariableValue>;

#[derive(Debug)]
pub enum RunPartOfCode {
    NoValue,
    Number(f64),
    Boolean(bool),
    BreakCycle,
    ReturnedValue(VariableValue)
}

#[derive(Debug, Clone)]
pub enum VariableValue {
    Number(f64),
    Function(Func)
}

#[derive(Debug, Clone)]
pub struct Func {
    args: Vec<String>,
    syntax_tree: Box<SyntaxTreeNode>
}

impl Func {
    fn new(args: Vec<String>, syntax_tree: &Box<SyntaxTreeNode>) -> Self {
        Self {
            args, syntax_tree: syntax_tree.clone()
        }
    }
    fn run(&self, args: Vec<f64>, vars_table: &RefCell<VarsTable>) -> f64 {
        if args.len() != self.args.len() {
            panic!() // semantic error: not enough or too much args
        }
        let vars_table: RefCell<VarsTable> = vars_table.clone();
        
        for (var_name, value) in self.args.iter().zip(args) {
            vars_table.borrow_mut().insert(var_name.clone(), VariableValue::Number(value));
        }
        let run_result = run_part_of_code(&self.syntax_tree, &vars_table);
        match run_result {
            RunPartOfCode::Number(num) => num,
            RunPartOfCode::ReturnedValue(val) => {
                if let VariableValue::Number(num) = val {
                    num
                } else {
                    panic!()
                }
            }
            _ => {dbg!(&run_result); panic!()}
        }
    }
}



fn run_part_of_code(syntax_tree: &SyntaxTreeNode, vars_table: &RefCell<VarsTable>) -> RunPartOfCode {
    use TokenName::*;
    match syntax_tree.token.name {
        Semicolon => {
            for child in &syntax_tree.childs {
                match run_part_of_code(child, vars_table) {
                    RunPartOfCode::BreakCycle => return RunPartOfCode::BreakCycle,
                    RunPartOfCode::ReturnedValue(val) => return RunPartOfCode::ReturnedValue(val),
                    // смысл в том, чтобы после break и return выполнение не пошло дальше, затем и слово "return"

                    _ => ()
                }
            }
            RunPartOfCode::NoValue
        }
        Assign => {
            if syntax_tree.childs[0].childs.is_empty() { // var declare/reassign
                if let TokenAttribute::StringLiteral(var_name) = &syntax_tree.childs[0].token.attribute {
                    if let RunPartOfCode::Number(new_value) = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                        vars_table.borrow_mut().insert(var_name.clone(), VariableValue::Number(new_value));
                        RunPartOfCode::NoValue
                    } else {
                        panic!()
                    }
                } else {
                    panic!()
                }
            } else { // func declare
                if let TokenAttribute::StringLiteral(func_name) = &syntax_tree.childs[0].token.attribute {
                    let args: Vec<String> = syntax_tree.childs[0].childs
                        .iter()
                        .map(
                            |n| 
                            if let TokenAttribute::StringLiteral(arg_name) = &n.token.attribute {
                                arg_name.clone()
                            } else {
                                panic!()
                            })
                        .collect();
                    let func_syntax_tree = &syntax_tree.childs[1];
                    vars_table.borrow_mut().insert(func_name.clone(), VariableValue::Function(Func::new(args, func_syntax_tree)));
                    RunPartOfCode::NoValue
                } else {
                    panic!()
                }
            }
        }
        Id => {
            if let TokenAttribute::StringLiteral(var_name) = &syntax_tree.token.attribute {
                match vars_table.borrow().get(var_name) {
                    Some(var_value) => match var_value {
                        VariableValue::Number(num) => RunPartOfCode::Number(*num),
                        VariableValue::Function(func) => {
                            let args: Vec<f64> = syntax_tree.childs
                                .iter()
                                .map(
                                    |n| 
                                    {
                                        let run_result = run_part_of_code(n, vars_table);
                                        if let RunPartOfCode::Number(num) = run_result {
                                            num
                                        } else {
                                            {dbg!(&syntax_tree); dbg!(&run_result); panic!()}
                                        }
                                    }
                                )
                                .collect();
                            RunPartOfCode::Number(func.run(args, vars_table))
                        }
                    },
                    None => {dbg!(vars_table); dbg!(syntax_tree);panic!()}
                }
            } else {
                panic!()
            }
        }
        Number => if let TokenAttribute::Numeric(num) = syntax_tree.token.attribute {
            RunPartOfCode::Number(num)
        } else { panic!() }

        And => {
            if let RunPartOfCode::Boolean(left) 
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if let RunPartOfCode::Boolean(right)
                = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                    RunPartOfCode::Boolean(left && right)
                } else {
                    panic!()
                }
            } else {
                panic!()
            }
        }
        Or => {
            if let RunPartOfCode::Boolean(left) 
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if let RunPartOfCode::Boolean(right)
                = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                    RunPartOfCode::Boolean(left || right)
                } else {
                    panic!()
                }
            } else {
                panic!()
            }
        }
        Not => {
            if let RunPartOfCode::Boolean(bool_value)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                RunPartOfCode::Boolean(!bool_value)
            } else {
                panic!()
            }
        }
        Comparison => {
            use ComparisonTokenAttribute::*;
            if let RunPartOfCode::Number(left)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if let RunPartOfCode::Number(right)
                = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                    if let TokenAttribute::ComparisonAttribute(comp_attr)
                    = &syntax_tree.token.attribute {
                        RunPartOfCode::Boolean(match comp_attr {
                            LT => left < right,
                            LE => left <= right,
                            GT => left > right,
                            GE => left >= right,
                            EQ => left == right,
                            NE => left != right
                        })
                    } else {
                        panic!()
                    }
                } else {
                    panic!()
                }
            } else {
                panic!()
            }
        }

        If => {
            if let RunPartOfCode::Boolean(bool_value)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if bool_value {
                    run_part_of_code(&syntax_tree.childs[1], vars_table)
                } else if syntax_tree.childs.len() == 3 {
                    run_part_of_code(&syntax_tree.childs[2], vars_table)
                } else {
                    RunPartOfCode::NoValue
                }
            } else {
                panic!()
            }
        }
        Repeat => {
            if let RunPartOfCode::Number(times)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                for _ in 0..(times as usize) {
                    match run_part_of_code(&syntax_tree.childs[1], vars_table) {
                        RunPartOfCode::BreakCycle => break,
                        RunPartOfCode::ReturnedValue(val) => return RunPartOfCode::ReturnedValue(val),
                        _ => ()
                    }
                };
                RunPartOfCode::NoValue
            } else {
                panic!()
            }
        }

        MathPlus => {
            if let RunPartOfCode::Number(left)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if let RunPartOfCode::Number(right)
                = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                    RunPartOfCode::Number(left + right)
                } else {
                    panic!()
                }
            } else {
                panic!()
            }
        }
        MathMinus => {
            if let RunPartOfCode::Number(left)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if let RunPartOfCode::Number(right)
                = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                    RunPartOfCode::Number(left - right)
                } else {
                    panic!()
                }
            } else {
                panic!()
            }
        }
        MathMultiplication => {
            if let RunPartOfCode::Number(left)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if let RunPartOfCode::Number(right)
                = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                    RunPartOfCode::Number(left * right)
                } else {
                    panic!()
                }
            } else {
                panic!()
            }
        }
        MathDivision => {
            if let RunPartOfCode::Number(left)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if let RunPartOfCode::Number(right)
                = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                    RunPartOfCode::Number(left / right)
                } else {
                    panic!()
                }
            } else {
                panic!()
            }
        }
        MathPower => {
            if let RunPartOfCode::Number(left)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if let RunPartOfCode::Number(right)
                = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                    RunPartOfCode::Number(left.powf(right))
                } else {
                    panic!()
                }
            } else {
                panic!()
            }
        }
        
        True => RunPartOfCode::Boolean(true),
        False => RunPartOfCode::Boolean(false),
        
        Print => {
            if let RunPartOfCode::Number(num) 
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                println!("{}", num);
                RunPartOfCode::NoValue
            } else {
                panic!()
            }
        }
        Input => {
            if let TokenAttribute::StringLiteral(var_name) = &syntax_tree.childs[0].token.attribute {
                if syntax_tree.childs.len() == 2 { 
                    if let TokenAttribute::StringLiteral(prompt) = &syntax_tree.childs[1].token.attribute {
                        println!("{}", prompt);
                    }
                }
                let mut new_value_string = String::new();
                match std::io::stdin().read_line(&mut new_value_string) {
                    Ok(_) => {},
                    Err(_) => panic!()
                };
                if let Ok(new_value) = parse_number(&new_value_string) {
                    vars_table.borrow_mut().insert(var_name.clone(), VariableValue::Number(new_value));
                } else {
                    println!("Не удалось прочитать число: {}", new_value_string)
                }
                RunPartOfCode::NoValue
            } else {
                panic!()
            }
        }
        
        Break => RunPartOfCode::BreakCycle,
        Return => {
            RunPartOfCode::ReturnedValue(
                if let RunPartOfCode::Number(num)
                = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                    VariableValue::Number(num)
                } else {
                    panic!()
                }
            )
        }
        

        _ => {dbg!(&syntax_tree); dbg!(&vars_table); panic!()}
    }
}

pub fn run_code(syntax_tree: SyntaxTreeNode) {
    let vars_table: VarsTable = HashMap::new();
    run_part_of_code(&syntax_tree, &RefCell::new(vars_table));
}

fn parse_number(input_text: &String) -> Result<f64, std::num::ParseFloatError>{
    let mut new_string = String::new();
    for ch in input_text.chars() {
        if ch.is_numeric() || ['-', '.', 'e'].contains(&ch) {
            new_string.push(ch);
        } else if ch == 'е' {
            new_string.push('e');
        }
    }
    new_string.parse::<f64>()
}

pub fn setup_cli_mode() -> RefCell<VarsTable> {
    RefCell::new(VarsTable::new())
}

pub fn cli_run(instruction: SyntaxTreeNode, vars_table: &RefCell<VarsTable>) -> RunPartOfCode {
    run_part_of_code(&instruction, vars_table)
}
