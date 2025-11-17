use std::hash::Hash;

use crate::token::{Object, Token};

#[derive(Debug, Clone)]
pub struct Assign {
    pub name: Token,
    pub value: Box<Expr>,
    pub uuid: u64,
}

impl Assign {
    pub fn new(name: Token, value: Expr, uuid: u64) -> Self {
        Self {
            name,
            value: Box::new(value),
            uuid,
        }
    }
}

#[derive(Debug, Clone)]

pub struct Binary {
    pub left: Box<Expr>,
    pub operator: Token,
    pub right: Box<Expr>,
    uuid: u64,
}

impl Binary {
    pub fn new(left: Expr, operator: Token, right: Expr, uuid: u64) -> Self {
        Self {
            left: Box::new(left),
            operator,
            right: Box::new(right),
            uuid,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Grouping {
    pub expression: Box<Expr>,
    uuid: u64,
}

impl Grouping {
    pub fn new(expression: Expr, uuid: u64) -> Self {
        Self {
            expression: Box::new(expression),
            uuid,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Literal {
    pub value: Object,
    uuid: u64,
}

impl Literal {
    pub fn new(value: Object, uuid: u64) -> Self {
        Self { value, uuid }
    }
}

#[derive(Debug, Clone)]
pub struct Unary {
    pub operator: Token,
    pub right: Box<Expr>,
    uuid: u64,
}

impl Unary {
    pub fn new(operator: Token, right: Expr, uuid: u64) -> Self {
        Self {
            operator,
            right: Box::new(right),
            uuid,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Variable {
    pub name: Token,
    uuid: u64,
}
impl Variable {
    pub fn new(name: Token, uuid: u64) -> Self {
        Self { name, uuid }
    }
}

#[derive(Debug, Clone)]
pub struct Logical {
    pub left: Box<Expr>,
    pub operator: Token,
    pub right: Box<Expr>,
    uuid: u64,
}

impl Logical {
    pub fn new(left: Expr, operator: Token, right: Expr, uuid: u64) -> Self {
        Logical {
            left: Box::new(left),
            operator,
            right: Box::new(right),
            uuid,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Call {
    pub callee: Box<Expr>,
    pub paren: Token,
    pub arguments: Vec<Expr>,
    uuid: u64,
}

impl Call {
    pub fn new(callee: Expr, paren: Token, arguments: Vec<Expr>, uuid: u64) -> Self {
        Self {
            callee: Box::new(callee),
            paren,
            arguments,
            uuid,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Get {
    pub object: Box<Expr>,
    pub name: Token,
    pub uuid: u64,
}

impl Get {
    pub fn new(object: Expr, name: Token, uuid: u64) -> Self {
        Self {
            object: Box::new(object),
            name,
            uuid,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Set {
    pub object: Box<Expr>,
    pub name: Token,
    pub value: Box<Expr>,
    pub uuid: u64,
}

impl Set {
    pub fn new(object: Expr, name: Token, value: Expr, uuid: u64) -> Self {
        Self {
            object: Box::new(object),
            name,
            value: Box::new(value),
            uuid,
        }
    }
}

#[derive(Debug, Clone)]
pub struct This {
    pub keyword: Token,
    pub uuid: u64,
}

impl This {
    pub fn new(keyword: Token, uuid: u64) -> Self {
        Self { keyword, uuid }
    }
}

#[derive(Debug, Clone)]
pub enum Expr {
    Assign(Assign),
    Binary(Binary),
    Call(Call),
    Get(Get),
    Grouping(Grouping),
    Literal(Literal),
    Logical(Logical),
    Set(Set),
    This(This),
    Unary(Unary),
    Variable(Variable),
}

pub trait Visitor<T> {
    fn visit_binary(&mut self, expr: &Binary) -> T;
    fn visit_grouping(&mut self, expr: &Grouping) -> T;
    fn visit_unary(&mut self, expr: &Unary) -> T;
    fn visit_literal(&mut self, expr: &Literal) -> T;
    fn visit_variable(&mut self, expr: &Variable) -> T;
    fn visit_assign(&mut self, expr: &Assign) -> T;
    fn visit_logical(&mut self, expr: &Logical) -> T;
    fn visit_call(&mut self, expr: &Call) -> T;
    fn visit_get(&mut self, expr: &Get) -> T;
    fn visit_set(&mut self, expr: &Set) -> T;
    fn visit_this(&mut self, expr: &This) -> T;
}

impl Expr {
    pub fn accept<T>(&self, visitor: &mut dyn Visitor<T>) -> T {
        match self {
            Expr::Assign(assign) => visitor.visit_assign(assign),
            Expr::Binary(binary) => visitor.visit_binary(binary),
            Expr::Grouping(grouping) => visitor.visit_grouping(grouping),
            Expr::Literal(literal) => visitor.visit_literal(literal),
            Expr::Unary(unary) => visitor.visit_unary(unary),
            Expr::Variable(variable) => visitor.visit_variable(variable),
            Expr::Logical(logical) => visitor.visit_logical(logical),
            Expr::Call(call) => visitor.visit_call(call),
            Expr::Get(get) => visitor.visit_get(get),
            Expr::Set(set) => visitor.visit_set(set),
            Expr::This(this) => visitor.visit_this(this),
        }
    }

    fn get_uid(&self) -> u64 {
        match self {
            Expr::Assign(assign) => assign.uuid,
            Expr::Binary(binary) => binary.uuid,
            Expr::Call(call) => call.uuid,
            Expr::Grouping(grouping) => grouping.uuid,
            Expr::Literal(literal) => literal.uuid,
            Expr::Logical(logical) => logical.uuid,
            Expr::Unary(unary) => unary.uuid,
            Expr::Variable(variable) => variable.uuid,
            Expr::Get(get) => get.uuid,
            Expr::Set(set) => set.uuid,
            Expr::This(this) => this.uuid,
        }
    }
}

impl Hash for Expr {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.get_uid().hash(state);
    }
}

impl PartialEq for Expr {
    fn eq(&self, other: &Self) -> bool {
        self.get_uid() == other.get_uid()
    }
}

impl Eq for Expr {}
