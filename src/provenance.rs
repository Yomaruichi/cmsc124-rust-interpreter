use crate::ast::{self, Expr};

use crate::token::Token;

/// A snapshot of the latest successful write, with syntactic dependency names.
#[derive(Clone)]
pub struct Provenance {
    pub line: usize,
    pub expression: String,
    pub dependencies: Vec<String>,
}

impl Provenance {
    pub fn from_expression(name: &Token, expr: &Expr) -> Self {
        let mut dependencies = Vec::new();

        collect_dependencies(expr, &mut dependencies);

        Provenance {
            line: name.line,
            expression: ast::print(expr),
            dependencies,
        }
    }
}

fn collect_dependencies(expr: &Expr, dependencies: &mut Vec<String>) {
    match expr {
        Expr::Variable(name) => {
            if !dependencies.contains(&name.lexeme) {
                dependencies.push(name.lexeme.clone());
            }
        }
        Expr::Unary { right, .. } => collect_dependencies(right, dependencies),
        Expr::Binary { left, right, .. } => {
            collect_dependencies(left, dependencies);

            collect_dependencies(right, dependencies);
        }
        Expr::Grouping(inner) => collect_dependencies(inner, dependencies),
        Expr::Assign { value, .. } => collect_dependencies(value, dependencies),
        Expr::Call { callee, arguments, .. } => {
            collect_dependencies(callee, dependencies);

            for argument in arguments {
                collect_dependencies(argument, dependencies);
            }
        }
        Expr::Literal(_) => {}
    }
}

/// Grouping a variable still refers to the same binding for introspection.
pub fn binding_name(expr: &Expr) -> Option<&Token> {
    match expr {
        Expr::Variable(name) => Some(name),
        Expr::Grouping(inner) => binding_name(inner),
        _ => None,
    }
}
