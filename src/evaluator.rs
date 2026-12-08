mod coercion;
use std::rc::Rc;

use std::ops::ControlFlow;
use crate::callable::{Argument, NamedProvenance, UserFunction};

use crate::provenance::{binding_name, Provenance};
use crate::environment::Environment;
use crate::ast::{Expr, Program, Stmt};
use crate::token::{Token, TokenType, Value};
use crate::evaluator::coercion::coerce_number;
 

 
// Keeps the operator token so the error can report a line number.
pub struct RuntimeError {
    pub token: Token,
    pub message: String,
}

// create runtime error constructor
impl RuntimeError {
    pub(crate) fn new(token: &Token, message: &str) -> Self {
        RuntimeError { token: token.clone(), message: message.to_string() }
    }
}

// just prints out where in the code was the error; line and message included
pub fn report_runtime_error(err: &RuntimeError) {
    eprintln!("[line {}] Runtime error: {}", err.token.line, err.message);
}
 
 

// File execution prints explicit output. REPL and --eval also echo expressions.
pub fn interpret(program: &Program, environment: &mut Environment, echo: bool) -> Result<(), RuntimeError> {
    let result = execute_statements(&program.statements, environment, echo).map(|_| ());

    // Errors and early exits can bypass the normal statement collection points.
    Environment::collect_cycles();

    result
}

pub(crate) fn execute_statements(statements: &[Stmt], environment: &mut Environment, echo: bool) -> Result<ControlFlow<Value>, RuntimeError> {
    for statement in statements {
        match statement {
            Stmt::Return(expr) => {
                let value = match expr {
                    Some(expr) => evaluate(expr, environment)?,
                    None => Value::Nil,
                };

                return Ok(ControlFlow::Break(value));
            }
            Stmt::Function { name, parameters, body } => {
                let function = UserFunction {
                    name: name.clone(),
                    parameters: parameters.clone(),
                    body: body.clone(),
                    closure: environment.clone(),
                };

                environment.define(name, Value::Function(Rc::new(function)));
            }
            Stmt::If { condition, then_branch, else_branch } => {
                let value = evaluate(condition, environment)?;

                if is_truthy(&value) {
                    let flow = execute_statements(std::slice::from_ref(then_branch.as_ref()), environment, false)?;

                    if flow.is_break() {
                        return Ok(flow);
                    }
                } else if let Some(branch) = else_branch {
                    let flow = execute_statements(std::slice::from_ref(branch.as_ref()), environment, false)?;

                    if flow.is_break() {
                        return Ok(flow);
                    }
                }
            }
            Stmt::While { condition, body } => {
                // Recheck after the body so assignments can end the loop.
                while is_truthy(&evaluate(condition, environment)?) {
                    let flow = execute_statements(std::slice::from_ref(body.as_ref()), environment, false)?;

                    if flow.is_break() {
                        return Ok(flow);
                    }
                }
            }
            Stmt::Block(statements) => {
                let enclosing = std::mem::replace(environment, Environment::new());
                *environment = Environment::enclosed(enclosing);
                // Save the result before restoring so an error cannot skip scope exit.
                let result = execute_statements(statements, environment, false);
                let block = std::mem::replace(environment, Environment::new());
                *environment = block.into_enclosing();
                let flow = result?;

                if flow.is_break() {
                    return Ok(flow);
                }
            }
            Stmt::Variable { name, initializer } => {
                let value = match initializer {
                    Some(expr) => evaluate(expr, environment)?,
                    None => Value::Nil,
                };
                let nil = Expr::Literal(Value::Nil);

                let expr = initializer.as_ref().unwrap_or(&nil);

                let provenance = Provenance::from_expression(name, expr);

                environment.define_with_provenance(name, value, provenance);
            }
            Stmt::Print(expr) => {
                let value = evaluate(expr, environment)?;
                println!("{}", stringify(&value));
            }
            Stmt::Expression(expr) => {
                let value = evaluate(expr, environment)?;
                if echo {
                    println!("{}", stringify(&value));
                }
            }
        }

        Environment::collect_cycles();
    }

    Ok(ControlFlow::Continue(()))
}

// runtime value -> output text. Unlike Value's Display (which keeps "5.0"
// for the tokenizer), whole numbers print as "5" here.
pub fn stringify(value: &Value) -> String {
    match value {
        Value::Number(n) => n.to_string(),
        Value::Boolean(n) => n.to_string(),
        Value::Nil => "nil".to_string(),
        other => other.to_string(),
    }
}

// Evaluates an expression tree, preserving literal/grouped values and propagating runtime errors.
// Unary ! accepts any Value through truthiness; unary minus accepts numbers only.
pub fn evaluate(expr: &Expr, environment: &mut Environment) -> Result<Value, RuntimeError> {

    // evaluate each enum type
    // start the backbone with literals first
    match expr {
        Expr::Call { callee, paren, arguments } => {
            let callee = evaluate(callee, environment)?;

            let mut values = Vec::new();

            for argument in arguments {
                let argument = match binding_name(argument) {
                    Some(name) => {
                        let binding = environment.get_binding(name)?;

                        Argument {
                            value: binding.value,
                            binding: Some(NamedProvenance {
                                name: name.lexeme.clone(),
                                provenance: binding.provenance,
                            }),
                        }
                    }
                    None => Argument {
                        value: evaluate(argument, environment)?,
                        binding: None,
                    },
                };

                values.push(argument);
            }

            let function = match callee {
                Value::Function(function) => function,
                _ => return Err(RuntimeError::new(paren, "Can only call functions.")),
            };

            if values.len() != function.arity() {
                let message = format!(
                    "Expected {} arguments but got {}.",
                    function.arity(),
                    values.len(),
                );

                return Err(RuntimeError::new(paren, &message));
            }

            function.call(values, paren)
        }
        Expr::Variable(name) => environment.get(name),
        Expr::Assign { name, value } => {
            let provenance = Provenance::from_expression(name, value);

            let value = evaluate(value, environment)?;

            environment.assign(name, value.clone(), provenance)?;

            Ok(value)
        }

        Expr::Literal(value)=> {
            return Ok(value.clone());
        }

        Expr::Unary{operator, right} => {
            let right = evaluate(right, environment)?;
            match operator.token_type {
                TokenType::MINUS => {
                    let n = number_unary(operator, &right)?;
                    Ok(Value::Number(-n))
                }
                TokenType::NOT => Ok(Value::Boolean(!is_truthy(&right))),

                // add an error here for a unsupported operator
                _ => todo!()
            }
        }

        Expr::Binary{left, operator, right} => {
            evaluate_binary(left, operator, right, environment)
        }

        Expr::Grouping (inner) => {
            evaluate(inner, environment)
        }
    }
}
 


// Extracts a numeric operand for unary minus; every non-number produces a runtime error.
fn number_unary(operator: &Token, value: &Value) -> Result<f64, RuntimeError>{
    coerce_number(operator, value)
}


// Accepts any runtime Value; nil, false, zero (including -0.0), and empty strings are falsey.
// Nonzero numbers and nonempty strings (including whitespace) are truthy without conversion.
fn is_truthy(value: &Value) -> bool {
    match value {
        Value::Nil => false,
        Value::Boolean(b) => *b,
        Value::Number(n) => *n != 0.0,
        Value::String(s) => !s.is_empty(),
        Value::Function(_) => true,
    }
}

// Evaluates left first; logical operators accept all values and skip right when left decides the result.
// Other operators evaluate both sides, then apply arithmetic, numeric ordering, or strict equality.
fn evaluate_binary(left: &Expr, operator: &Token, right: &Expr, environment: &mut Environment) -> Result<Value, RuntimeError> {
 
    let l = evaluate(left, environment)?;
    match operator.token_type {
        TokenType::AT => {
            if !is_truthy(&l) {
                return Ok(Value::Boolean(false));
            }
            return Ok(Value::Boolean(is_truthy(&evaluate(right, environment)?)));
        }
        TokenType::OKAYA => {
            if is_truthy(&l) {
                return Ok(Value::Boolean(true));
            }
            return Ok(Value::Boolean(is_truthy(&evaluate(right, environment)?)));
        }
        _ => {}
    }
    let r = evaluate(right, environment)?;
 
    match operator.token_type {
        
     
        TokenType::MINUS => {
            let (a, b) = number_operands(operator, &l, &r)?;
            Ok(Value::Number(a - b))
        }
        TokenType::STAR => {
            let (a, b) = number_operands(operator, &l, &r)?;
            Ok(Value::Number(a * b))
        }
        TokenType::SLASH => {
            let (a, b) = number_operands(operator, &l, &r)?;
            if b == 0.0 {
                return Err(RuntimeError::new(operator, "Division by zero."));
            }
            Ok(Value::Number(a / b))
        }

        TokenType::MODULO => {
            let (a, b) = number_operands(operator, &l, &r)?;
            if b == 0.0 {
                return Err(RuntimeError::new(operator, "Modulo by zero."));
            }
            Ok(Value::Number(a % b))
        }

        TokenType::PLUS => {
            if matches!(l, Value::Nil) || matches!(r, Value::Nil) {
                return Err(RuntimeError::new(operator, "Nil cannot be used in arithmetic."));
            }
            if matches!(l, Value::String(_)) || matches!(r, Value::String(_)) {
                return Ok(Value::String(stringify(&l) + &stringify(&r)));
            }
            let (a, b) = number_operands(operator, &l, &r)?;
            Ok(Value::Number(a + b))
        },

        TokenType::GREATER | TokenType::GREATEREQUAL | TokenType::LESS | TokenType::LESSEQUAL => {
            if matches!(l, Value::Nil) || matches!(r, Value::Nil) {
                return Err(RuntimeError::new(operator, "Nil cannot be used in comparisons."));
            }
            let (a, b) = number_operands(operator, &l, &r)?;
            let result = match operator.token_type {
                TokenType::GREATER => a > b,
                TokenType::GREATEREQUAL => a >= b,
                TokenType::LESS => a < b,
                _ => a <= b, // This arm can only be LESSEQUAL after the outer match.
            };
            Ok(Value::Boolean(result))
        }
        // Value equality compares types and values; function values use identity.
        TokenType::EQUALEQUAL => Ok(Value::Boolean(l == r)),
        TokenType::NOTEQUAL => Ok(Value::Boolean(l != r)),

        (_) => todo!()
    }
}

// Extracts two numeric operands for arithmetic and ordering; no boolean conversion is performed.
// The operator token preserves the source line when either value fails the shared type check.
fn number_operands(operator: &Token, left: &Value, right: &Value) -> Result<(f64, f64), RuntimeError> {
    Ok((coerce_number(operator, left)?, coerce_number(operator, right)?))
}
