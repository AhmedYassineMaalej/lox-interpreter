use crate::{
    interpreter::{Exception, Interpreter},
    token::Object,
};

pub trait Callable {
    fn arity(&self) -> usize;
    fn call(&self, interpreter: &mut Interpreter, args: Vec<Object>) -> Result<Object, Exception>;
}

#[derive(Debug, Clone)]
pub struct NativeFunction {
    pub arity: usize,
    pub callable: fn(&mut Interpreter, Vec<Object>) -> Object,
}

impl Callable for NativeFunction {
    fn arity(&self) -> usize {
        self.arity
    }

    fn call(&self, interpreter: &mut Interpreter, args: Vec<Object>) -> Result<Object, Exception> {
        Ok((self.callable)(interpreter, args))
    }
}

impl NativeFunction {
    pub fn new(arity: usize, callable: fn(&mut Interpreter, Vec<Object>) -> Object) -> Self {
        Self { arity, callable }
    }
}
