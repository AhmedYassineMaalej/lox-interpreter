use std::{
    cell::RefCell,
    fmt::{Debug, Display},
    rc::Rc,
};

use crate::{
    lox_callable::NativeFunction, lox_class::LoxClass, lox_function::LoxFunction,
    lox_instance::LoxInstance, token_type::TokenType,
};
#[allow(clippy::struct_field_names)]
#[derive(Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub lexeme: String,
    pub literal: Option<Object>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub enum Object {
    String(String),
    Number(f64),
    Boolean(bool),
    NativeFunction(NativeFunction),
    LoxFunction(LoxFunction),
    LoxClass(LoxClass),
    LoxInstance(Rc<RefCell<LoxInstance>>),
    Nil,
}

impl Display for Object {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Object::Boolean(b) => write!(f, "{}", *b),
            Object::String(s) => write!(f, "{s}"),
            Object::Number(n) => {
                let mut text = n.to_string();
                if let Some(int_text) = text.strip_prefix(".0") {
                    text = int_text.to_string();
                }
                write!(f, "{text}")
            }
            Object::Nil => write!(f, "nil"),
            Object::NativeFunction(_) => write!(f, "<native fn>"),
            Object::LoxFunction(_) => write!(f, "<fn>"),
            Object::LoxClass(class) => write!(f, "<class> {}", class.name),
            Object::LoxInstance(lox_instance) => write!(f, "{}", lox_instance.borrow()),
        }
    }
}

impl Token {
    pub fn new(token_type: TokenType, lexeme: &str, literal: Option<Object>, line: usize) -> Self {
        Self {
            token_type,
            lexeme: lexeme.to_string(),
            literal,
            line,
        }
    }
}

impl Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:?} {} {:?}",
            self.token_type, self.lexeme, self.literal
        )
    }
}
