
use std::collections::HashMap;
use std::cell::RefCell;

use crate::parser::part_of_code::SyntaxTreeNode;
use crate::token::{TokenName, TokenAttribute, ComparisonTokenAttribute};
use crate::exception::{
    compile_error,
    compile_base_boolean_expression_error, 
    compile_base_math_error, 
    compile_base_semantic_error, 
    compile_name_error, 
    compile_semantic_error
};


pub type VarsTable = HashMap<String, VariableValue>;

#[derive(Debug)]
pub enum RunPartOfCode {
    NoValue,
    Error(String),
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
    fn run(&self, args: Vec<f64>, vars_table: &RefCell<VarsTable>) -> Result<f64, String> {
        if args.len() != self.args.len() {
            return Err(compile_semantic_error("Несовпадение в количестве аргументов при вызове функции")) // semantic error: not enough or too much args
        }
        let vars_table: RefCell<VarsTable> = vars_table.clone();
        
        for (var_name, value) in self.args.iter().zip(args) {
            vars_table.borrow_mut().insert(var_name.clone(), VariableValue::Number(value));
        }
        let run_result = run_part_of_code(&self.syntax_tree, &vars_table);
        match run_result {
            RunPartOfCode::Number(num) => Ok(num),
            RunPartOfCode::ReturnedValue(val) => {
                if let VariableValue::Number(num) = val {
                    Ok(num)
                } else {
                    Err(compile_base_semantic_error())
                }
            }
            _ => {Err(compile_base_semantic_error())}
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
                        RunPartOfCode::Error(compile_semantic_error(&format!("Невозможно присвоить переменной '{}' это значение", var_name)))
                    }
                } else {
                    RunPartOfCode::Error(compile_semantic_error(&format!("Невозможно присвоить значение")))
                }
            } else { // func declare
                if let TokenAttribute::StringLiteral(func_name) = &syntax_tree.childs[0].token.attribute {
                    let mut args: Vec<String> = Vec::new();
                    for child in &syntax_tree.childs[0].childs {
                        if let TokenAttribute::StringLiteral(arg_name) = &child.token.attribute {
                            args.push(arg_name.clone())
                        } else {
                            return RunPartOfCode::Error(compile_semantic_error("неверное название аргумента при объявлении функции"))
                        }
                    }
                    let func_syntax_tree = &syntax_tree.childs[1];
                    vars_table.borrow_mut().insert(func_name.clone(), VariableValue::Function(Func::new(args, func_syntax_tree)));
                    RunPartOfCode::NoValue
                } else {
                    RunPartOfCode::Error(compile_semantic_error("Ошибка в именовании функциии"))
                }
            }
        }
        Id => {
            if let TokenAttribute::StringLiteral(var_name) = &syntax_tree.token.attribute {
                match vars_table.borrow().get(var_name) {
                    Some(var_value) => match var_value {
                        VariableValue::Number(num) => RunPartOfCode::Number(*num),
                        VariableValue::Function(func) => {
                            let mut args: Vec<f64> = Vec::new();

                            for child in &syntax_tree.childs {
                                let run_result = run_part_of_code(&child, vars_table);
                                if let RunPartOfCode::Number(num) = run_result {
                                    args.push(num)
                                } else {
                                    return RunPartOfCode::Error(compile_semantic_error(&format!("Неверный тип аргумента для функции '{}'", var_name)))
                                }
                            }

                            match func.run(args, vars_table) {
                                Ok(num) => RunPartOfCode::Number(num),
                                Err(msg) => RunPartOfCode::Error(msg)
                            }
                        }
                    },
                    None => RunPartOfCode::Error(
                        compile_name_error(var_name)
                    )
                }
            } else {
                RunPartOfCode::Error(compile_base_semantic_error())
            }
        }
        Number => if let TokenAttribute::Numeric(num) = syntax_tree.token.attribute {
            RunPartOfCode::Number(num)
        } else { RunPartOfCode::Error(compile_base_semantic_error()) }

        And => {
            if let RunPartOfCode::Boolean(left) 
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if let RunPartOfCode::Boolean(right)
                = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                    RunPartOfCode::Boolean(left && right)
                } else {
                    RunPartOfCode::Error(compile_base_boolean_expression_error())
                }
            } else {
                RunPartOfCode::Error(compile_base_boolean_expression_error())
            }
        }
        Or => {
            if let RunPartOfCode::Boolean(left) 
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if let RunPartOfCode::Boolean(right)
                = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                    RunPartOfCode::Boolean(left || right)
                } else {
                    RunPartOfCode::Error(compile_base_boolean_expression_error())
                }
            } else {
                RunPartOfCode::Error(compile_base_boolean_expression_error())
            }
        }
        Not => {
            if let RunPartOfCode::Boolean(bool_value)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                RunPartOfCode::Boolean(!bool_value)
            } else {
                RunPartOfCode::Error(compile_base_boolean_expression_error())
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
                        RunPartOfCode::Error(compile_base_boolean_expression_error())
                    }
                } else {
                    RunPartOfCode::Error(compile_base_boolean_expression_error())
                }
            } else {
                RunPartOfCode::Error(compile_base_boolean_expression_error())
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
                RunPartOfCode::Error(compile_base_boolean_expression_error())
            }
        }
        Repeat => {
            if let RunPartOfCode::Number(times)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                for _ in 0..(times as usize) {
                    match run_part_of_code(&syntax_tree.childs[1], vars_table) {
                        RunPartOfCode::BreakCycle => break,
                        RunPartOfCode::ReturnedValue(val) => return RunPartOfCode::ReturnedValue(val),
                        RunPartOfCode::Error(msg) => return RunPartOfCode::Error(msg),
                        _ => ()
                    }
                };
                RunPartOfCode::NoValue
            } else {
                RunPartOfCode::Error(compile_semantic_error("количество повторений в цикле должно быть числом"))
            }
        }

        MathPlus => {
            if let RunPartOfCode::Number(left)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if let RunPartOfCode::Number(right)
                = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                    RunPartOfCode::Number(left + right)
                } else {
                    RunPartOfCode::Error(compile_base_math_error())
                }
            } else {
                RunPartOfCode::Error(compile_base_math_error())
            }
        }
        MathMinus => {
            if let RunPartOfCode::Number(left)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if let RunPartOfCode::Number(right)
                = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                    RunPartOfCode::Number(left - right)
                } else {
                    RunPartOfCode::Error(compile_base_math_error())
                }
            } else {
                RunPartOfCode::Error(compile_base_math_error())
            }
        }
        MathMultiplication => {
            if let RunPartOfCode::Number(left)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if let RunPartOfCode::Number(right)
                = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                    RunPartOfCode::Number(left * right)
                } else {
                    RunPartOfCode::Error(compile_base_math_error())
                }
            } else {
                RunPartOfCode::Error(compile_base_math_error())
            }
        }
        MathDivision => {
            if let RunPartOfCode::Number(left)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if let RunPartOfCode::Number(right)
                = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                    RunPartOfCode::Number(left / right)
                } else {
                    RunPartOfCode::Error(compile_base_math_error())
                }
            } else {
                RunPartOfCode::Error(compile_base_math_error())
            }
        }
        MathPower => {
            if let RunPartOfCode::Number(left)
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                if let RunPartOfCode::Number(right)
                = run_part_of_code(&syntax_tree.childs[1], vars_table) {
                    RunPartOfCode::Number(left.powf(right))
                } else {
                    RunPartOfCode::Error(compile_base_math_error())
                }
            } else {
                RunPartOfCode::Error(compile_base_math_error())
            }
        }
        
        True => RunPartOfCode::Boolean(true),
        False => RunPartOfCode::Boolean(false),
        
        Print => {
            if syntax_tree.childs[0].token.name == TokenName::StringLiteral {
                if let TokenAttribute::StringLiteral(text_to_print) = &syntax_tree.childs[0].token.attribute {
                    println!("{}", text_to_print);
                }
                return RunPartOfCode::NoValue
            } 
            if let RunPartOfCode::Number(num) 
            = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                println!("{}", num);
                RunPartOfCode::NoValue
            } else {
                RunPartOfCode::Error(compile_semantic_error("напечатать можно только число или строковый литерал"))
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
                    Err(_) => return RunPartOfCode::Error(compile_error("Ошибка во время выполнения", "не удалось прочитать текст"))
                };
                if let Ok(new_value) = parse_number(&new_value_string) {
                    vars_table.borrow_mut().insert(var_name.clone(), VariableValue::Number(new_value));
                } else {
                    return RunPartOfCode::Error(compile_semantic_error("ввести можно только число в формате 00.00e00"))
                }
                RunPartOfCode::NoValue
            } else {
                RunPartOfCode::Error(compile_semantic_error("ввести значение можно только в переменную"))
            }
        }
        
        Break => RunPartOfCode::BreakCycle,
        Return => {
            RunPartOfCode::ReturnedValue(
                if let RunPartOfCode::Number(num)
                = run_part_of_code(&syntax_tree.childs[0], vars_table) {
                    VariableValue::Number(num)
                } else {
                    return RunPartOfCode::Error(compile_semantic_error("вернуть из функции можно только число"))
                }
            )
        }
        

        _ => {RunPartOfCode::Error(compile_base_semantic_error())}
    }
}

pub fn run_code(syntax_tree: SyntaxTreeNode) -> Result<(), String>{
    let vars_table: VarsTable = HashMap::new();
    match run_part_of_code(&syntax_tree, &RefCell::new(vars_table)) {
        RunPartOfCode::Error(msg) => Err(msg),
        _ => Ok(())
    }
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

pub fn cli_run(instruction: SyntaxTreeNode, vars_table: &RefCell<VarsTable>) -> Result<RunPartOfCode, String> {
    let result = run_part_of_code(&instruction, vars_table);
    match result {
        RunPartOfCode::Error(msg) => Err(msg),
        _ => Ok(result)
    }
}
