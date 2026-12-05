use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use crate::evaluator::RuntimeError;
use crate::token::{Token, Value};

/// Cloning an environment shares its bindings rather than copying their values.
#[derive(Clone)]
pub struct Environment {
    scope: Rc<RefCell<Scope>>,
}

struct Scope {
    values: HashMap<String, Value>,
    enclosing: Option<Environment>,
}

impl Environment {
    pub fn new() -> Self {
        Environment {
            scope: Rc::new(RefCell::new(Scope {
                values: HashMap::new(),
                enclosing: None,
            })),
        }
    }

    pub fn enclosed(enclosing: Environment) -> Self {
        Environment {
            scope: Rc::new(RefCell::new(Scope {
                values: HashMap::new(),
                enclosing: Some(enclosing),
            })),
        }
    }

    // Only a block environment has a parent.
    pub fn into_enclosing(self) -> Environment {
        self.scope.borrow().enclosing.clone()
            .expect("block environment must have an enclosing scope")
    }

    // A declaration becomes visible after its initializer succeeds.
    // Redeclaring a name replaces its value in the current environment.
    pub fn define(&mut self, name: &Token, value: Value) {
        self.scope.borrow_mut().values.insert(name.lexeme.clone(), value);
    }

    pub fn get(&self, name: &Token) -> Result<Value, RuntimeError> {
        let scope = self.scope.borrow();

        match scope.values.get(&name.lexeme) {
            Some(value) => Ok(value.clone()),
            None => match &scope.enclosing {
                Some(enclosing) => enclosing.get(name),
                None => Err(RuntimeError::new(name, &format!("Undefined variable '{}'.", name.lexeme))),
            },
        }
    }

    // Release the local borrow before searching the enclosing scope.
    pub fn assign(&mut self, name: &Token, value: Value) -> Result<(), RuntimeError> {
        let mut scope = self.scope.borrow_mut();

        if let Some(binding) = scope.values.get_mut(&name.lexeme) {
            *binding = value;

            return Ok(());
        }

        let enclosing = scope.enclosing.clone();

        drop(scope);

        match enclosing {
            Some(mut enclosing) => enclosing.assign(name, value),
            None => Err(RuntimeError::new(name, &format!("Undefined variable '{}'.", name.lexeme))),
        }
    }
}
