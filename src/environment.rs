use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use crate::evaluator::RuntimeError;
use crate::token::{Token, Value};

use crate::provenance::Provenance;

// Weak entries let the collector find cycles without keeping scopes alive itself.
thread_local! {
    static SCOPES: RefCell<Vec<Weak<RefCell<Scope>>>> = const { RefCell::new(Vec::new()) };
}

struct FunctionReferences {
    strong_count: usize,
    binding_count: usize,
    captured_scope: Option<usize>,
}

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
        Self::create(None)
    }

    fn create(enclosing: Option<Environment>) -> Self {
        let scope = Rc::new(RefCell::new(Scope {
            values: HashMap::new(),
            enclosing,
        }));

        SCOPES.with(|scopes| scopes.borrow_mut().push(Rc::downgrade(&scope)));

        Environment { scope }
    }

    // Register built-ins once for a new file execution or REPL session.
    pub fn with_natives() -> Self {
        let mut environment = Environment::new();

        crate::natives::install(&mut environment);

        environment
    }

    pub fn enclosed(enclosing: Environment) -> Self {
        Self::create(Some(enclosing))
    }

    /// Break cycles unreachable from live environment handles or function values.
    pub fn collect_cycles() {
        let scopes: Vec<_> = SCOPES.with(|registry| {
            registry.borrow().iter().filter_map(Weak::upgrade).collect()
        });

        let indices: HashMap<_, _> = scopes.iter().enumerate()
            .map(|(index, scope)| (Rc::as_ptr(scope), index))
            .collect();

        let mut incoming = vec![0; scopes.len()];

        let mut edges = vec![Vec::new(); scopes.len()];

        let mut functions: HashMap<usize, FunctionReferences> = HashMap::new();

        for (index, scope) in scopes.iter().enumerate() {
            let scope = scope.borrow();

            if let Some(enclosing) = &scope.enclosing {
                let parent = indices[&Rc::as_ptr(&enclosing.scope)];

                incoming[parent] += 1;

                edges[index].push(parent);
            }

            for binding in scope.values.values() {
                if let Value::Function(function) = &binding.value {
                    let identity = Rc::as_ptr(function) as *const () as usize;

                    let captured_scope = function.closure().map(|environment| {
                        indices[&Rc::as_ptr(&environment.scope)]
                    });

                    let references = functions.entry(identity).or_insert_with(|| {
                        // One function object owns one capture, even when it has aliases.
                        if let Some(captured) = captured_scope {
                            incoming[captured] += 1;
                        }

                        FunctionReferences {
                            strong_count: Rc::strong_count(function),
                            binding_count: 0,
                            captured_scope,
                        }
                    });

                    references.binding_count += 1;

                    if let Some(captured) = captured_scope {
                        edges[index].push(captured);
                    }
                }
            }
        }

        let mut reachable = vec![false; scopes.len()];

        let mut pending = Vec::new();

        for (index, scope) in scopes.iter().enumerate() {
            // Subtract graph-owned references and this collector's temporary handle.
            if Rc::strong_count(scope) > incoming[index] + 1 {
                pending.push(index);
            }
        }

        for references in functions.values() {
            // A function on the Rust stack can keep a capture alive independently.
            if references.strong_count > references.binding_count {
                if let Some(captured) = references.captured_scope {
                    pending.push(captured);
                }
            }
        }

        while let Some(index) = pending.pop() {
            if !reachable[index] {
                reachable[index] = true;

                pending.extend(edges[index].iter().copied());
            }
        }

        for (index, scope) in scopes.iter().enumerate() {
            if !reachable[index] {
                let mut scope = scope.borrow_mut();

                scope.values.clear();

                scope.enclosing = None;
            }
        }

        drop(scopes);

        SCOPES.with(|registry| {
            registry.borrow_mut().retain(|scope| scope.strong_count() > 0);
        });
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
