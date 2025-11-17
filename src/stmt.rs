use crate::{expr::Expr, token::Token};

#[derive(Debug, Clone)]
pub enum Stmt {
    Block(Block),
    Class(Class),
    Expression(Expression),
    Function(Function),
    If(If),
    Print(Print),
    Return(Return),
    Var(Var),
    While(While),
}

#[derive(Clone, Debug)]
pub struct Class {
    pub name: Token,
    pub methods: Vec<Stmt>,
}

impl Class {
    pub fn new(name: Token, methods: Vec<Stmt>) -> Self {
        Self { name, methods }
    }
}

#[derive(Debug, Clone)]
pub struct If {
    pub condition: Box<Expr>,
    pub then_branch: Box<Stmt>,
    pub else_branch: Option<Box<Stmt>>,
}

impl If {
    pub fn new(condition: Expr, then_branch: Stmt, else_branch: Option<Stmt>) -> Self {
        Self {
            condition: Box::new(condition),
            then_branch: Box::new(then_branch),
            else_branch: else_branch.map(Box::new),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Return {
    pub keyword: Token,
    pub value: Option<Box<Expr>>,
}

impl Return {
    pub fn new(keyword: Token, value: Option<Expr>) -> Self {
        Self {
            keyword,
            value: value.map(Box::new),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Function {
    pub name: Token,
    pub params: Vec<Token>,
    pub body: Vec<Stmt>,
}

impl Function {
    pub fn new(name: Token, params: Vec<Token>, body: Vec<Stmt>) -> Self {
        Self { name, params, body }
    }
}

#[derive(Debug, Clone)]
pub struct Block {
    pub statements: Vec<Stmt>,
}

impl Block {
    pub fn new(statements: Vec<Stmt>) -> Self {
        Self { statements }
    }
}

#[derive(Debug, Clone)]
pub struct Var {
    pub name: Token,
    pub initializer: Box<Option<Expr>>,
}

impl Var {
    pub fn new(name: Token, initilializer: Option<Expr>) -> Self {
        Self {
            name,
            initializer: Box::new(initilializer),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Expression {
    pub expression: Box<Expr>,
}

impl Expression {
    pub fn new(expression: Expr) -> Self {
        Self {
            expression: Box::new(expression),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Print {
    pub expression: Box<Expr>,
}

impl Print {
    pub fn new(expression: Expr) -> Self {
        Self {
            expression: Box::new(expression),
        }
    }
}

#[derive(Debug, Clone)]
pub struct While {
    pub condition: Box<Expr>,
    pub body: Box<Stmt>,
}

impl While {
    pub fn new(condition: Expr, body: Stmt) -> Self {
        Self {
            condition: Box::new(condition),
            body: Box::new(body),
        }
    }
}

pub trait Visitor<T> {
    fn visit_expression(&mut self, stmt: &Expression) -> T;
    fn visit_print(&mut self, stmt: &Print) -> T;
    fn visit_var(&mut self, stmt: &Var) -> T;
    fn visit_block(&mut self, stmt: &Block) -> T;
    fn visit_if(&mut self, stmt: &If) -> T;
    fn visit_while(&mut self, stmt: &While) -> T;
    fn visit_function(&mut self, stmt: &Function) -> T;
    fn visit_return(&mut self, stmt: &Return) -> T;
    fn visit_class(&mut self, stmt: &Class) -> T;
}

impl Stmt {
    pub fn accept<T>(&self, visitor: &mut dyn Visitor<T>) -> T {
        match self {
            Stmt::Expression(expression) => visitor.visit_expression(expression),
            Stmt::Print(print) => visitor.visit_print(print),
            Stmt::Var(var) => visitor.visit_var(var),
            Stmt::Block(block) => visitor.visit_block(block),
            Stmt::If(if_stmt) => visitor.visit_if(if_stmt),
            Stmt::While(while_stmt) => visitor.visit_while(while_stmt),
            Stmt::Function(function) => visitor.visit_function(function),
            Stmt::Return(return_stmt) => visitor.visit_return(return_stmt),
            Stmt::Class(class) => visitor.visit_class(class),
        }
    }
}
