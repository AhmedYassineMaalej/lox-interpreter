use std::collections::HashMap;

use crate::{
    expr::{self, Assign, Binary, Call, Expr, Grouping, Literal, This, Unary, Variable},
    interpreter::Interpreter,
    stmt::{self, Block, Class, Expression, Function, Print, Return, Stmt, Var, While},
    token::Token,
};

#[derive(Debug, Clone, PartialEq, Copy)]
enum FunctionType {
    None,
    Function,
    Initializer,
    Method,
}

#[derive(Clone, Copy, PartialEq)]
enum ClassType {
    None,
    Class,
}

pub struct Resolver<'a> {
    interpreter: &'a mut Interpreter,
    scopes: Vec<HashMap<String, bool>>,
    current_function: FunctionType,
    current_class: ClassType,
}

impl Resolver<'_> {
    pub fn new(interpreter: &mut Interpreter) -> Resolver {
        Resolver {
            interpreter,
            scopes: Vec::new(),
            current_function: FunctionType::None,
            current_class: ClassType::None,
        }
    }

    pub fn resolve_stmts(&mut self, statements: &Vec<Stmt>) -> IResult<()> {
        statements
            .iter()
            .try_for_each(|stmt| self.resolve_stmt(stmt))
    }

    fn resolve_stmt(&mut self, stmt: &Stmt) -> IResult<()> {
        stmt.accept(self)
    }

    fn resolve_expr(&mut self, expr: &Expr) -> IResult<()> {
        expr.accept(self)
    }

    fn resolve_local(&mut self, expr: &Expr, name: &Token) {
        for i in (0..self.scopes.len()).rev() {
            if self.scopes[i].contains_key(&name.lexeme) {
                let hops_away = self.scopes.len() - 1 - i;
                self.interpreter.resolve(expr, hops_away);
                return;
            }
        }
    }

    fn resolve_function(
        &mut self,
        function: &Function,
        function_type: FunctionType,
    ) -> IResult<()> {
        let enclosing_function = self.current_function;
        self.current_function = function_type;

        self.begin_scope();

        for param in &function.params {
            self.declare(param)?;
            self.define(param);
        }
        let result = self.resolve_stmts(&function.body);

        self.end_scope();
        self.current_function = enclosing_function;

        result
    }

    fn begin_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn end_scope(&mut self) {
        self.scopes.pop();
    }

    fn declare(&mut self, name: &Token) -> IResult<()> {
        let Some(scope) = self.scopes.last_mut() else {
            return Ok(());
        };

        if scope.contains_key(&name.lexeme) {
            return Err(ResolverError::new(
                name.clone(),
                "Already a variable with this name in this scope.",
            ));
        }

        scope.insert(name.lexeme.clone(), false);
        Ok(())
    }

    fn define(&mut self, name: &Token) {
        if self.scopes.is_empty() {
            return;
        }

        let scope = self.scopes.last_mut().unwrap();
        scope.insert(name.lexeme.clone(), true);
    }
}

pub struct ResolverError {
    pub token: Token,
    pub message: String,
}

impl ResolverError {
    pub fn new(token: Token, message: &str) -> Self {
        Self {
            token,
            message: message.to_string(),
        }
    }
}

type IResult<T> = Result<T, ResolverError>;

impl expr::Visitor<IResult<()>> for Resolver<'_> {
    fn visit_variable(&mut self, expr: &Variable) -> IResult<()> {
        if let Some(scope) = self.scopes.last() {
            if let Some(false) = scope.get(&expr.name.lexeme) {
                return Err(ResolverError::new(
                    expr.name.clone(),
                    "Can't read local variables in its own initializer.",
                ));
            }
        }

        self.resolve_local(&Expr::Variable(expr.clone()), &expr.name);
        Ok(())
    }

    fn visit_binary(&mut self, expr: &Binary) -> IResult<()> {
        self.resolve_expr(&expr.left)?;
        self.resolve_expr(&expr.right)?;
        Ok(())
    }

    fn visit_grouping(&mut self, expr: &Grouping) -> IResult<()> {
        self.resolve_expr(&expr.expression)
    }

    fn visit_unary(&mut self, expr: &Unary) -> IResult<()> {
        self.resolve_expr(&expr.right)
    }

    fn visit_literal(&mut self, _expr: &Literal) -> IResult<()> {
        Ok(())
    }

    fn visit_assign(&mut self, expr: &Assign) -> IResult<()> {
        self.resolve_expr(&expr.value)?;
        self.resolve_local(&Expr::Assign(expr.clone()), &expr.name);
        Ok(())
    }

    fn visit_logical(&mut self, expr: &expr::Logical) -> IResult<()> {
        self.resolve_expr(&expr.left)?;
        self.resolve_expr(&expr.right)?;
        Ok(())
    }

    fn visit_call(&mut self, expr: &Call) -> IResult<()> {
        self.resolve_expr(&expr.callee)?;
        for argument in &expr.arguments {
            self.resolve_expr(argument)?;
        }

        Ok(())
    }

    fn visit_get(&mut self, expr: &expr::Get) -> IResult<()> {
        self.resolve_expr(&expr.object)
    }

    fn visit_set(&mut self, expr: &expr::Set) -> IResult<()> {
        self.resolve_expr(&expr.value)?;
        self.resolve_expr(&expr.object)
    }

    fn visit_this(&mut self, expr: &This) -> IResult<()> {
        if self.current_class == ClassType::None {
            return Err(ResolverError::new(
                expr.keyword.clone(),
                "Can't use 'this' outside of a class.",
            ));
        }

        self.resolve_local(&Expr::This(expr.clone()), &expr.keyword);

        Ok(())
    }
}

impl stmt::Visitor<IResult<()>> for Resolver<'_> {
    fn visit_var(&mut self, stmt: &Var) -> IResult<()> {
        self.declare(&stmt.name)?;

        if let Some(initializer)  = stmt.initializer.as_ref() {
            self.resolve_expr(initializer)?;
        }

        self.define(&stmt.name);
        Ok(())
    }

    fn visit_block(&mut self, stmt: &Block) -> IResult<()> {
        self.begin_scope();
        let result = self.resolve_stmts(&stmt.statements);
        self.end_scope();

        result
    }

    fn visit_expression(&mut self, stmt: &Expression) -> IResult<()> {
        self.resolve_expr(&stmt.expression)
    }

    fn visit_print(&mut self, stmt: &Print) -> IResult<()> {
        self.resolve_expr(&stmt.expression)
    }

    fn visit_if(&mut self, stmt: &stmt::If) -> IResult<()> {
        self.resolve_expr(&stmt.condition)?;
        self.resolve_stmt(&stmt.then_branch)?;
        if let Some(else_branch) = &stmt.else_branch {
            self.resolve_stmt(else_branch.as_ref())?;
        }
        Ok(())
    }

    fn visit_while(&mut self, stmt: &While) -> IResult<()> {
        self.resolve_expr(&stmt.condition)?;
        self.resolve_stmt(&stmt.body)?;
        Ok(())
    }

    fn visit_function(&mut self, stmt: &Function) -> IResult<()> {
        self.declare(&stmt.name)?;
        self.define(&stmt.name);

        self.resolve_function(stmt, FunctionType::Function)
    }

    fn visit_return(&mut self, stmt: &Return) -> IResult<()> {
        if self.current_function == FunctionType::None {
            return Err(ResolverError::new(
                stmt.keyword.clone(),
                "Can't return from top-level",
            ));
        }

        if let Some(value) = &stmt.value {
            if self.current_function == FunctionType::Initializer {
                return Err(ResolverError::new(
                    stmt.keyword.clone(),
                    "Can't return a value from an initializer",
                ));
            }

            self.resolve_expr(value.as_ref())?;
        }

        Ok(())
    }

    fn visit_class(&mut self, stmt: &Class) -> IResult<()> {
        let enclosing_class = self.current_class;
        self.current_class = ClassType::Class;
        let result = self.declare(&stmt.name);
        self.define(&stmt.name);

        self.begin_scope();

        self.scopes
            .last_mut()
            .unwrap()
            .insert(String::from("this"), true);

        for method in &stmt.methods {
            let Stmt::Function(method) = method else {
                unreachable!()
            };
            let mut decleration = FunctionType::Method;
            if method.name.lexeme == "init" {
                decleration = FunctionType::Initializer;
            }
            self.resolve_function(method, decleration)?;
        }

        self.end_scope();
        self.current_class = enclosing_class;
        result
    }
}
