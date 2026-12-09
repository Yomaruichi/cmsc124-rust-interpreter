use std::fmt;

use std::ops::ControlFlow;
use crate::ast::Stmt;
use crate::environment::Environment;
use crate::evaluator::{execute_statements, RuntimeError};
use crate::token::{Token, Value};

use crate::provenance::Provenance;

// Keep a variable argument's origin so introspection works through native aliases.
pub struct Argument {
    pub value: Value,
    pub binding: Option<NamedProvenance>,
}

pub struct NamedProvenance {
    pub name: String,
    pub provenance: Provenance,
}

pub trait Callable: fmt::Debug {
    fn name(&self) -> &str;
    fn arity(&self) -> usize;

    // Native functions have no captured environment.
    fn closure(&self) -> Option<&Environment> {
        None
    }

    fn call(&self, arguments: Vec<Argument>, paren: &Token) -> Result<Value, RuntimeError>;
}

pub struct UserFunction {
    pub name: Token,
    pub parameters: Vec<Token>,
    pub body: Vec<Stmt>,
    pub closure: Environment,
}

// Avoid recursively formatting the environment containing this function.
impl fmt::Debug for UserFunction {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("UserFunction")
            .field("name", &self.name.lexeme)
            .field("parameters", &self.parameters)
            .finish()
    }
}

impl Callable for UserFunction {
    fn name(&self) -> &str {
        &self.name.lexeme
    }

    fn arity(&self) -> usize {
        self.parameters.len()
    }

    fn closure(&self) -> Option<&Environment> {
        Some(&self.closure)
    }

    fn call(&self, arguments: Vec<Argument>, _paren: &Token) -> Result<Value, RuntimeError> {
        // Each call has fresh locals linked to the definition's scope.
        let mut environment = Environment::enclosed(self.closure.clone());

        for (parameter, argument) in self.parameters.iter().zip(arguments) {
            environment.define(parameter, argument.value);
        }

        match execute_statements(&self.body, &mut environment, false)? {
            ControlFlow::Break(value) => Ok(value),
            ControlFlow::Continue(()) => Ok(Value::Nil),
        }
    }
}
