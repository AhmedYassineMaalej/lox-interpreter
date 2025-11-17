#![warn(clippy::pedantic)]
#![allow(dead_code)]

mod environment;
mod expr;
mod interpreter;
mod lox;
mod lox_callable;
mod lox_function;
mod parser;
mod resolver;
mod scanner;
mod stmt;
mod token;
mod token_type;
mod lox_class;
mod lox_instance;

use std::env;

use lox::Lox;

fn main() {
    let mut lox = Lox::new();
    let args: Vec<String> = env::args().skip(1).collect();
    lox.main(&args).unwrap();
}
