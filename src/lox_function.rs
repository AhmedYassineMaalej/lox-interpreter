use std::{cell::RefCell, fmt::Display, rc::Rc};

use crate::{
    environment::Environment,
    interpreter::{Exception, Interpreter},
    lox_callable::Callable,
    lox_instance::LoxInstance,
    stmt::Function,
    token::Object,
};

#[derive(Clone, Debug)]
pub struct LoxFunction {
    pub decleration: Box<Function>,
    pub closure: Rc<RefCell<Environment>>,
    pub is_initializer: bool,
}

impl LoxFunction {
    pub fn new(
        decleration: Function,
        closure: Rc<RefCell<Environment>>,
        is_initializer: bool,
    ) -> Self {
        Self {
            decleration: Box::new(decleration),
            closure,
            is_initializer,
        }
    }

    pub fn bind(&self, instance: Rc<RefCell<LoxInstance>>) -> LoxFunction {
        let environment = Environment::new_local(&self.closure);
        environment
            .borrow_mut()
            .define(&String::from("this"), Object::LoxInstance(instance));

        LoxFunction::new(*self.decleration.clone(), environment, self.is_initializer)
    }
}

impl Callable for LoxFunction {
    fn arity(&self) -> usize {
        self.decleration.params.len()
    }

    fn call(
        &self,
        interpreter: &mut Interpreter,
        arguments: Vec<Object>,
    ) -> Result<Object, Exception> {
        let environment = Environment::new_local(&self.closure);
        for i in 0..self.decleration.params.len() {
            environment.borrow_mut().define(
                &self.decleration.params.get(i).unwrap().lexeme,
                arguments.get(i).unwrap().clone(),
            );
        }

        if let Err(Exception::Return(value)) =
            interpreter.execute_block(&self.decleration.body, environment)
        {
            if self.is_initializer {
                return self.closure.borrow().get_at(0, "this");
            }
            return Ok(value);
        }

        if self.is_initializer {
            return self.closure.borrow().get_at(0, "this");
        }
        Ok(Object::Nil)
    }
}

impl Display for LoxFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<fn {}>", self.decleration.name.lexeme)
    }
}
