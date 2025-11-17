use std::{cell::RefCell, collections::HashMap, fmt::Display, rc::Rc};

use crate::{
    interpreter::Exception,
    lox_class::LoxClass,
    token::{Object, Token},
};

#[derive(Debug, Clone)]
pub struct LoxInstance {
    class: LoxClass,
    fields: HashMap<String, Object>,
}

impl LoxInstance {
    pub fn new(class: LoxClass) -> Rc<RefCell<Self>> {
        let instance = Self {
            class,
            fields: HashMap::new(),
        };

        Rc::new(RefCell::new(instance))
    }

    pub fn get(
        &self,
        name: &Token,
        instance_ref: Rc<RefCell<LoxInstance>>,
    ) -> Result<Object, Exception> {
        if let Some(object) = self.fields.get(&name.lexeme) {
            return Ok(object.clone());
        }

        if let Some(Object::LoxFunction(method)) = self.class.find_method(name.lexeme.clone()) {
            let bound_method = method.bind(instance_ref.clone());
            return Ok(Object::LoxFunction(bound_method));
        }
        Err(Exception::runtime_error(
            name.clone(),
            &format!("Undefined property '{}'.", name.lexeme),
        ))
    }

    pub fn set(&mut self, name: &Token, value: Object) -> Result<Object, Exception> {
        self.fields.insert(name.lexeme.clone(), value);
        Ok(Object::Nil)
    }
}

impl Display for LoxInstance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} instance", self.class.name)
    }
}
