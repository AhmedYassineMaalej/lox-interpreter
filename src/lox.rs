use std::fs;
use std::io;
use std::io::BufRead;
use std::io::Write;
use std::process;

use crate::interpreter::Exception;
use crate::interpreter::Interpreter;
use crate::interpreter::RuntimeError;
use crate::parser::ParseError;
use crate::parser::Parser;
use crate::resolver::Resolver;
use crate::scanner::Scanner;
use crate::token::Token;
use crate::token_type::TokenType;

pub struct Lox {
    had_error: bool,
    had_runtime_error: bool,
    interpreter: Interpreter,
}

impl Lox {
    pub fn new() -> Self {
        Self {
            had_error: false,
            had_runtime_error: false,
            interpreter: Interpreter::new(),
        }
    }

    pub fn main(&mut self, args: &[String]) -> Result<(), io::Error> {
        match args {
            [path] => self.run_file(path.clone()),
            [] => {
                self.run_prompt();
                Ok(())
            }
            _ => {
                println!("Usage: rlox [script]");
                process::exit(64);
            }
        }
    }

    fn run_prompt(&mut self) {
        let input = io::stdin();
        let mut reader = io::BufReader::new(input);

        loop {
            print!("> ");
            io::stdout().flush().unwrap();
            let mut line = String::new();
            if reader.read_line(&mut line).is_err() {
                break;
            }
            self.run(line);
            self.had_error = false;
        }
    }

    fn run_file(&mut self, path: String) -> Result<(), io::Error> {
        let bytes = fs::read(path)?;
        self.run(String::from_utf8(bytes).unwrap());
        if self.had_error {
            process::exit(65);
        }
        if self.had_runtime_error {
            process::exit(70);
        }

        Ok(())
    }

    fn run(&mut self, source: String) {
        let mut scanner = Scanner::new(source);
        let tokens: &Vec<Token> = scanner.scan_tokens(self);

        let mut parser = Parser::new(tokens.clone(), self);
        let mut statements = Vec::new();
        for statement in parser.parse() {
            match statement {
                Ok(stmt) => statements.push(stmt),
                Err(_error) => (), // self.parse_error(token, message),
            }
        }

        if self.had_error {
            return;
        }

        let mut resolver= Resolver::new(&mut self.interpreter);
        if let Err(e) =  resolver.resolve_stmts(&statements) {
            self.had_error = true;
            self.parse_error(&e.token, &e.message);
        }

        if self.had_error {
            return;
        }

        match self.interpreter.interpret(&statements) {
            Ok(()) => (), // todo
            Err(exception) => match exception {
                Exception::RuntimeError(runtime_error) => self.runtime_error(runtime_error),
                Exception::Return(_object) => unreachable!(),
            },
        }
    }

    pub fn error(&mut self, line: usize, message: &str) {
        self.report(line, "", message);
    }

    fn report(&mut self, line: usize, place: &str, message: &str) {
        eprintln!("[line {line}] Error {place}: {message}");
        self.had_error = true;
    }



    pub fn parse_error(&mut self, token: &Token, message: &str) -> ParseError {
        if token.token_type == TokenType::Eof {
            self.report(token.line, " at end", message);
        } else {
            self.report(
                token.line,
                &(String::from(" at '") + &token.lexeme + "'"),
                message,
            );
        }

        ParseError
    }

    pub fn runtime_error(&mut self, error: RuntimeError) {
        let message = error.message;
        let line = error.token.line;
        eprintln!("[line {line}]: {message}");
        self.had_runtime_error = true;
    }
}
