use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{
    environment::Environment,
    expr::{
        self, Assign, Binary, Call, Expr, Grouping, Literal, Logical, Set, This, Unary, Variable,
    },
    lox_callable::{Callable, NativeFunction},
    lox_function::LoxFunction,
    stmt::{self, Block, Class, Expression, Function, If, Print, Return, Stmt, Var, While},
    token::{Object, Token},
    token_type::TokenType,
};
use crate::{expr::Get, lox_class::LoxClass};

type IResult<T> = Result<T, Exception>;

pub enum Exception {
    RuntimeError(RuntimeError),
    Return(Object),
}

impl Exception {
    pub fn runtime_error(token: Token, message: &str) -> Self {
        Self::RuntimeError(RuntimeError::new(token, message))
    }
}

pub struct RuntimeError {
    pub token: Token,
    pub message: String,
}

impl RuntimeError {
    pub fn new(token: Token, message: &str) -> Self {
        Self {
            token,
            message: message.to_string(),
        }
    }
}

#[derive(Debug)]
pub struct Interpreter {
    pub environment: Rc<RefCell<Environment>>,
    pub globals: Rc<RefCell<Environment>>,
    pub locals: HashMap<Expr, usize>,
}

impl expr::Visitor<IResult<Object>> for Interpreter {
    fn visit_binary(&mut self, expr: &Binary) -> IResult<Object> {
        let left = self.evaluate(&expr.left)?;
        let right = self.evaluate(&expr.right)?;

        match expr.operator.token_type {
            TokenType::Minus => {
                let (left, right) = Self::check_number_operands(expr, left, right)?;
                Ok(Object::Number(left - right))
            }
            TokenType::Slash => {
                let (left, right) = Self::check_number_operands(expr, left, right)?;
                Ok(Object::Number(left / right))
            }
            TokenType::Star => {
                let (left, right) = Self::check_number_operands(expr, left, right)?;
                Ok(Object::Number(left * right))
            }
            TokenType::Plus => match (left, right) {
                (Object::Number(left), Object::Number(right)) => Ok(Object::Number(left + right)),
                (Object::String(left), Object::String(right)) => Ok(Object::String(left + &right)),
                _ => Err(Exception::runtime_error(
                    expr.operator.clone(),
                    "Operands must be two numbers or two strings.",
                )),
            },
            TokenType::Greater => {
                let (left, right) = Self::check_number_operands(expr, left, right)?;
                Ok(Object::Boolean(left > right))
            }
            TokenType::GreaterEqual => {
                let (left, right) = Self::check_number_operands(expr, left, right)?;
                Ok(Object::Boolean(left >= right))
            }
            TokenType::Less => {
                let (left, right) = Self::check_number_operands(expr, left, right)?;
                Ok(Object::Boolean(left < right))
            }
            TokenType::LessEqual => {
                let (left, right) = Self::check_number_operands(expr, left, right)?;
                Ok(Object::Boolean(left <= right))
            }
            TokenType::BangEqual => Ok(Object::Boolean(!Self::is_equal(left, right))),
            TokenType::EqualEqual => Ok(Object::Boolean(Self::is_equal(left, right))),
            _ => unreachable!(),
        }
    }

    fn visit_grouping(&mut self, expr: &Grouping) -> IResult<Object> {
        self.evaluate(&expr.expression)
    }

    fn visit_unary(&mut self, expr: &Unary) -> IResult<Object> {
        let right = self.evaluate(&expr.right)?;

        match expr.operator.token_type {
            TokenType::Minus => {
                let float = Self::check_number_operand(expr, &right)?;
                Ok(Object::Number(-float))
            }
            TokenType::Bang => {
                let boolean = Self::is_truthy(&right);
                Ok(Object::Boolean(!boolean))
            }
            _ => unreachable!(),
        }
    }

    fn visit_literal(&mut self, expr: &Literal) -> IResult<Object> {
        let Literal { value: object, .. } = expr;
        Ok(object.clone())
    }

    fn visit_variable(&mut self, expr: &Variable) -> IResult<Object> {
        self.look_up_variable(expr.name.clone(), &Expr::Variable(expr.clone()))
    }

    fn visit_assign(&mut self, expr: &Assign) -> IResult<Object> {
        let value = self.evaluate(&expr.value)?;

        let distance = self.locals.get(&Expr::Assign(expr.clone()));
        match distance {
            Some(dist) => {
                self.environment
                    .borrow_mut()
                    .assign_at(*dist, &expr.name, value.clone())?;
            }
            None => self
                .globals
                .borrow_mut()
                .assign(&expr.name, value.clone())?,
        }

        Ok(value)
    }

    fn visit_logical(&mut self, expr: &Logical) -> IResult<Object> {
        let left = self.evaluate(&expr.left)?;

        if expr.operator.token_type == TokenType::Or {
            if Self::is_truthy(&left) {
                return Ok(left);
            }
        } else if !Self::is_truthy(&left) {
            return Ok(left);
        }

        self.evaluate(&expr.right)
    }

    fn visit_call(&mut self, expr: &Call) -> IResult<Object> {
        let callee = self.evaluate(&expr.callee)?;

        let mut arguments = Vec::new();
        for argument in &expr.arguments {
            arguments.push(self.evaluate(argument)?);
        }

        match callee {
            Object::NativeFunction(function) => {
                if function.arity() != arguments.len() {
                    return Err(Exception::runtime_error(
                        expr.paren.clone(),
                        &format!(
                            "Expected {} arguments but got {} arguments.",
                            function.arity(),
                            arguments.len()
                        ),
                    ));
                }
                function.call(self, arguments)
            }
            Object::LoxFunction(function) => {
                if function.arity() != arguments.len() {
                    return Err(Exception::runtime_error(
                        expr.paren.clone(),
                        &format!(
                            "Expected {} arguments but got {} arguments.",
                            function.arity(),
                            arguments.len()
                        ),
                    ));
                }
                function.call(self, arguments)
            }
            Object::LoxClass(function) => {
                if function.arity() != arguments.len() {
                    return Err(Exception::runtime_error(
                        expr.paren.clone(),
                        &format!(
                            "Expected {} arguments but got {} arguments.",
                            function.arity(),
                            arguments.len()
                        ),
                    ));
                }
                function.call(self, arguments)
            }
            _ => Err(Exception::runtime_error(
                expr.paren.clone(),
                "Can only call functions and classes",
            )),
        }
    }

    fn visit_get(&mut self, expr: &Get) -> IResult<Object> {
        let object = self.evaluate(&expr.object)?;
        if let Object::LoxInstance(instance) = object {
            return instance.borrow().get(&expr.name, instance.clone());
        }

        Err(Exception::runtime_error(
            expr.name.clone(),
            "Only instances have properties",
        ))
    }

    fn visit_set(&mut self, expr: &Set) -> IResult<Object> {
        let object = self.evaluate(&expr.object)?;

        if let Object::LoxInstance(instance) = object {
            let value = self.evaluate(&expr.value)?;
            instance.borrow_mut().set(&expr.name, value.clone())?;
            Ok(value)
        } else {
            Err(Exception::runtime_error(
                expr.name.clone(),
                "Only instances have fields.",
            ))
        }
    }

    fn visit_this(&mut self, expr: &This) -> IResult<Object> {
        self.look_up_variable(expr.keyword.clone(), &Expr::This(expr.clone()))
    }
}

impl stmt::Visitor<IResult<()>> for Interpreter {
    fn visit_expression(&mut self, stmt: &Expression) -> IResult<()> {
        self.evaluate(&stmt.expression).map(|_object| ())
    }

    fn visit_print(&mut self, stmt: &Print) -> IResult<()> {
        let value = self.evaluate(&stmt.expression)?;
        println!("{value}");
        Ok(())
    }

    fn visit_var(&mut self, stmt: &Var) -> IResult<()> {
        let mut value = Object::Nil;
        if stmt.initializer.is_some() {
            let expr = stmt.initializer.as_ref().as_ref().unwrap();
            value = self.evaluate(expr)?;
        }

        self.environment
            .borrow_mut()
            .define(&stmt.name.lexeme, value);
        Ok(())
    }

    fn visit_block(&mut self, stmt: &Block) -> IResult<()> {
        self.execute_block(&stmt.statements, self.environment.clone())
    }

    fn visit_if(&mut self, stmt: &If) -> IResult<()> {
        if Self::is_truthy(&self.evaluate(&stmt.condition)?) {
            self.execute(&stmt.then_branch)?;
        } else if let Some(else_branch) = &stmt.else_branch {
            self.execute(else_branch)?;
        }

        Ok(())
    }

    fn visit_while(&mut self, stmt: &While) -> IResult<()> {
        while Self::is_truthy(&self.evaluate(&stmt.condition)?) {
            self.execute(&stmt.body)?;
        }

        Ok(())
    }

    fn visit_function(&mut self, stmt: &Function) -> IResult<()> {
        let function = LoxFunction::new(stmt.clone(), self.environment.clone(), false);
        self.environment
            .borrow_mut()
            .define(&stmt.name.lexeme, Object::LoxFunction(function));
        Ok(())
    }

    fn visit_return(&mut self, stmt: &Return) -> IResult<()> {
        let value = match &stmt.value {
            Some(expr) => self.evaluate(expr)?,
            None => Object::Nil,
        };

        Err(Exception::Return(value))
    }

    fn visit_class(&mut self, stmt: &Class) -> IResult<()> {
        self.environment
            .borrow_mut()
            .define(&stmt.name.lexeme, Object::Nil);

        let mut methods = HashMap::new();
        for method in &stmt.methods {
            let Stmt::Function(method) = method else {
                unreachable!()
            };
            let function = LoxFunction::new(
                method.clone(),
                self.environment.clone(),
                method.name.lexeme == "init",
            );
            methods.insert(method.name.lexeme.clone(), function);
        }

        let class = LoxClass::new(&stmt.name.lexeme, methods);
        self.environment
            .borrow_mut()
            .assign(&stmt.name, Object::LoxClass(class))?;
        Ok(())
    }
}

impl Interpreter {
    pub fn new() -> Self {
        let globals = Environment::new_global();
        globals.borrow_mut().define(
            "clock",
            Object::NativeFunction(NativeFunction::new(0, |_, _| {
                let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
                Object::Number(timestamp.as_secs_f64())
            })),
        );

        Self {
            globals: Rc::clone(&globals),
            environment: Rc::clone(&globals),
            locals: HashMap::new(),
        }
    }

    pub fn interpret(&mut self, statements: &[Stmt]) -> Result<(), Exception> {
        for statement in statements {
            self.execute(statement)?;
        }

        Ok(())
    }

    fn evaluate(&mut self, expr: &Expr) -> Result<Object, Exception> {
        expr.accept(self)
    }

    fn execute(&mut self, stmt: &Stmt) -> Result<(), Exception> {
        stmt.accept(self)
    }

    fn look_up_variable(&mut self, name: Token, expr: &Expr) -> IResult<Object> {
        if let Some(distance) = self.locals.get(expr) {
            self.environment.borrow().get_at(*distance, &name.lexeme)
        } else {
            self.globals.borrow().get(&name)
        }
    }

    pub fn execute_block(
        &mut self,
        statements: &[Stmt],
        environment: Rc<RefCell<Environment>>,
    ) -> Result<(), Exception> {
        let previous = self.environment.clone();
        self.environment = environment;

        let result = statements.iter().try_for_each(|stmt| self.execute(stmt));

        self.environment = previous;
        result
    }

    #[allow(clippy::float_cmp)]
    fn is_equal(a: Object, b: Object) -> bool {
        match (a, b) {
            (Object::String(a), Object::String(b)) => a == b,
            (Object::Number(a), Object::Number(b)) => a == b,
            (Object::Boolean(a), Object::Boolean(b)) => a == b,
            (Object::Nil, Object::Nil) => true,
            _ => false,
        }
    }

    fn is_truthy(object: &Object) -> bool {
        !matches!(object, Object::Boolean(false) | Object::Nil)
    }

    fn check_number_operands(expr: &Binary, a: Object, b: Object) -> Result<(f64, f64), Exception> {
        let (Object::Number(a), Object::Number(b)) = (a, b) else {
            return Err(Exception::runtime_error(
                expr.operator.clone(),
                "Operands must be numbers",
            ));
        };
        Ok((a, b))
    }

    fn check_number_operand(expr: &Unary, a: &Object) -> Result<f64, Exception> {
        let &Object::Number(a) = a else {
            return Err(Exception::runtime_error(
                expr.operator.clone(),
                "Operand must be a number",
            ));
        };
        Ok(a)
    }

    pub fn resolve(&mut self, expr: &Expr, depth: usize) {
        self.locals.insert(expr.clone(), depth);
    }
}
