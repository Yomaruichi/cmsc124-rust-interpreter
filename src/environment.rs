use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use crate::evaluator::RuntimeError;
use crate::token::{Token, Value};

use crate::provenance::Provenance;

/// Cloning an environment shares its bindings rather than copying their values.
#[derive(Clone)]
pub struct Environment {
    scope: Rc<RefCell<Scope>>,
}

struct Scope {
    values: HashMap<String, Binding>,
    enclosing: Option<Environment>,
}

#[derive(Clone)]
pub struct Binding {
    pub value: Value,
    pub provenance: Provenance,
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

    // Register built-ins once for a new file execution or REPL session.
    pub fn with_natives() -> Self {
        let mut environment = Environment::new();

        crate::natives::install(&mut environment);

        environment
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
        let provenance = Provenance {
            line: name.line,
            expression: value.to_string(),
            dependencies: Vec::new(),
        };

        self.define_with_provenance(name, value, provenance);
    }

    pub fn define_with_provenance(&mut self, name: &Token, value: Value, provenance: Provenance) {
        let binding = Binding { value, provenance };

        self.scope.borrow_mut().values.insert(name.lexeme.clone(), binding);
    }

    pub fn get(&self, name: &Token) -> Result<Value, RuntimeError> {
        Ok(self.get_binding(name)?.value)
    }

    pub fn get_binding(&self, name: &Token) -> Result<Binding, RuntimeError> {
        let scope = self.scope.borrow();

        match scope.values.get(&name.lexeme) {
            Some(binding) => Ok(binding.clone()),
            None => match &scope.enclosing {
                Some(enclosing) => enclosing.get_binding(name),
                None => Err(RuntimeError::new(name, &format!("Undefined variable '{}'.", name.lexeme))),
            },
        }
    }

    // Release the local borrow before searching the enclosing scope.
    pub fn assign(&mut self, name: &Token, value: Value, provenance: Provenance) -> Result<(), RuntimeError> {
        let mut scope = self.scope.borrow_mut();

        if let Some(binding) = scope.values.get_mut(&name.lexeme) {
            *binding = Binding { value, provenance };

            return Ok(());
        }

        let enclosing = scope.enclosing.clone();

        drop(scope);

        match enclosing {
            Some(mut enclosing) => enclosing.assign(name, value, provenance),
            None => Err(RuntimeError::new(name, &format!("Undefined variable '{}'.", name.lexeme))),
        }
    }
}
