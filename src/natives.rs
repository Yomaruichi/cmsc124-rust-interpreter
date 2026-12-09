use std::rc::Rc;

use crate::callable::{Argument, Callable};

use crate::environment::Environment;

use crate::evaluator::{stringify, RuntimeError};

use crate::token::{Token, TokenType, Value};

#[derive(Debug)]
enum NativeFunction {
    Ano,
    Tsismis,
}

/// Shared type names for the query native and the provenance report.
pub fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Boolean(_) => "boolean",
        Value::Nil => "nil",
        Value::Function(_) => "function",
    }
}

pub fn install(environment: &mut Environment) {
    for native in [NativeFunction::Ano, NativeFunction::Tsismis] {
        let name = Token {
            token_type: TokenType::IDENTIFIER,
            lexeme: native.name().to_string(),
            literal: None,
            line: 0,
        };

        environment.define(&name, Value::Function(Rc::new(native)));
    }
}

impl Callable for NativeFunction {
    fn name(&self) -> &str {
        match self {
            NativeFunction::Ano => "ano",
            NativeFunction::Tsismis => "tsismis",
        }
    }

    fn arity(&self) -> usize {
        1
    }

    fn call(&self, arguments: Vec<Argument>, paren: &Token) -> Result<Value, RuntimeError> {
        // The evaluator checks arity for both native and user functions.
        let argument = &arguments[0];

        match self {
            NativeFunction::Ano => Ok(Value::String(type_name(&argument.value).to_string())),
            NativeFunction::Tsismis => {
                let binding = argument.binding.as_ref().ok_or_else(|| {
                    RuntimeError::new(paren, "tsismis() expects a variable name.")
                })?;

                let dependencies = if binding.provenance.dependencies.is_empty() {
                    "none".to_string()
                } else {
                    binding.provenance.dependencies.join(", ")
                };

                let report = format!(
                    "{} = {}
Type: {}
Last write line: {}
Expression: {}
Dependencies: {}",
                    binding.name,
                    stringify(&argument.value),
                    type_name(&argument.value),
                    binding.provenance.line,
                    binding.provenance.expression,
                    dependencies,
                );

                Ok(Value::String(report))
            }
        }
    }
}
