use std::{
    cell::RefCell,
    collections::{HashMap, hash_map::Entry},
    fmt::Debug,
    rc::Rc,
};

use crate::{
    interpreter::Exception,
    token::{Object, Token},
};

pub type EnvRef = Rc<RefCell<Environment>>;

pub struct Environment {
    enclosing: Option<EnvRef>,
    pub values: HashMap<String, Object>,
}

impl Environment {
    pub fn new_global() -> EnvRef {
        Rc::new(RefCell::new(Environment {
            enclosing: None,
            values: HashMap::new(),
        }))
    }

    pub fn new_local(enclosing: &EnvRef) -> EnvRef {
        Rc::new(RefCell::new(Environment {
            enclosing: Some(enclosing.clone()),
            values: HashMap::new(),
        }))
    }

    pub fn define(&mut self, name: &str, value: Object) {
        self.values.insert(String::from(name), value);
    }

    pub fn get_at(&self, distance: usize, name: &str) -> Result<Object, Exception> {
        if distance == 0 {
            return Ok(self.values.get(name).unwrap().clone());
        }

        if let Some(enclosing) = &self.enclosing {
            return enclosing.borrow().get_at(distance - 1, name);
        }

        panic!("Could not find local scope that variable {name} belongs to");
    }

    pub fn get(&self, name: &Token) -> Result<Object, Exception> {
        if let Some(value) = self.values.get(&name.lexeme) {
            return Ok(value.clone());
        }

        if let Some(enclosing) = &self.enclosing {
            return enclosing.borrow().get(name);
        }

        Err(Exception::runtime_error(
            name.clone(),
            &format!("Undefined variable '{}'.", &name.lexeme),
        ))
    }

    pub fn assign(&mut self, name: &Token, value: Object) -> Result<(), Exception> {
        if let Entry::Occupied(mut e) = self.values.entry(name.lexeme.clone()) {
            e.insert(value.clone());
            return Ok(());
        }

        if let Some(enclosing) = &mut self.enclosing {
            return enclosing.borrow_mut().assign(name, value);
        }

        Err(Exception::runtime_error(
            name.clone(),
            &format!("Undefined variable '{}'.", name.lexeme),
        ))
    }

    pub fn assign_at(
        &mut self,
        distance: usize,
        name: &Token,
        value: Object,
    ) -> Result<(), Exception> {
        if distance == 0 {
            self.values.insert(name.lexeme.clone(), value);
            return Ok(());
        }

        self.enclosing
            .as_ref()
            .unwrap()
            .borrow_mut()
            .assign_at(distance - 1, name, value)
    }
}

impl Debug for Environment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Environment")
            .field("enclosing", &self.enclosing)
            .field("values", &self.values)
            .finish()
    }
}
