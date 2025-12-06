
use std::env;

use parser::part_of_code::{PartOfCode, SyntaxTreeNode};

pub mod parser;
pub mod preprocessor;
pub mod lexer;
pub mod exception;
mod run_code;
mod constants;
mod string;
mod token;

fn main() {
    let args = parse_args();
    if args.len() == 1 {
        run_cli_mode();
    } else {
        let path = args.get(1).unwrap();
        let src_code_text = read_file(path);
        match run_code_from_file(src_code_text) {
            Err(msg) => {
                print_cli_error(msg);
                std::process::exit(0)
            },
            Ok(_) => ()
        };
    }
    loop {}
}



fn run_cli_mode() {
    println!("Язык MFL - консольный режим");
    let vars_table = run_code::setup_cli_mode();
    let mut instruction_text: String = String::new();
    loop {
        // let _ = std::io::stdout().write(">>> \n".as_bytes());

        instruction_text.clear();
        let _ = std::io::stdin().read_line(&mut instruction_text);

        let instruction = match handle_cli_instruction(&instruction_text) {
            Ok(v) => v,
            Err(msg) => {
                print_cli_error(msg);
                continue
            }
        };

        match run_code::cli_run(instruction, &vars_table) {
            Err(msg) => print_cli_error(msg),
            Ok(res) => match res {
                run_code::RunPartOfCode::Number(num) => println!(">>> {}", num),
                _ => println!()
            }
        }
    }
}

fn print_cli_error(msg: String) {
    println!("ERROR: {}", msg)
}

fn handle_cli_instruction(instruction_text: &String) -> Result<SyntaxTreeNode, String> {
    parser::part_of_code::Instruction::new(
        lexer::scan(
            &preprocessor::preprocess(instruction_text)
        )?
    ).parse()
}

fn run_code_from_file(src_code_text: String) -> Result<(), String> {
    let preprocessed_text: String = preprocessor::preprocess(&src_code_text);
    // dbg!(&preprocessed_text);
    let tokens = lexer::scan(&preprocessed_text)?;
    // dbg!(&tokens);
    let ats = parser::parse(tokens)?;
    // dbg!(&ats);
    run_code::run_code(ats)
}

fn parse_args() -> Vec<String> {
    let args: Vec<String> = env::args().collect();
    args
}

fn read_file(path: &String) -> String {
    std::fs::read_to_string(path)
        .expect("File not found")
}


