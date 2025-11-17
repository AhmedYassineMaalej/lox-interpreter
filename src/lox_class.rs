use std::collections::HashMap;

use crate::{
    interpreter::{Exception, Interpreter},
    lox_callable::Callable,
    lox_function::LoxFunction,
    lox_instance::LoxInstance,
    token::Object,
};

#[derive(Clone, Debug)]
pub struct LoxClass {
    pub name: String,
    pub methods: HashMap<String, LoxFunction>,
}

impl LoxClass {
    pub fn new(name: &str, methods: HashMap<String, LoxFunction>) -> Self {
        Self {
            name: name.to_string(),
            methods,
        }
    }

    pub fn find_method(&self, lexeme: String) -> Option<Object> {
        if let Some(method) = self.methods.get(&lexeme) {
            return Some(Object::LoxFunction(method.clone()));
        }

        None
    }
}

impl Callable for LoxClass {
    fn arity(&self) -> usize {
        if let Some(Object::LoxFunction(init)) = self.find_method("init".to_string()) {
            return init.arity();
        }

        0
    }

    fn call(&self, interpreter: &mut Interpreter, args: Vec<Object>) -> Result<Object, Exception> {
        let instance = LoxInstance::new(self.clone());

        if let Some(initializer) = self.find_method("init".to_owned()) {
            match initializer {
                Object::LoxFunction(initializer) => {
                    initializer.bind(instance.clone()).call(interpreter, args)?;
                }
                _ => panic!("initializer is not a function!"),
            }
        }

        Ok(Object::LoxInstance(instance.clone()))
    }
}
