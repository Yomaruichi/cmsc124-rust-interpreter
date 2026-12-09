use crate::token::{Token, Value};

/// Root of the tree: statements in source order.
#[derive(Debug, Clone)]
pub struct Program {
    pub statements: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Return(Option<Expr>),
    Function { name: Token, parameters: Vec<Token>, body: Vec<Stmt> },
    If { condition: Expr, then_branch: Box<Stmt>, else_branch: Option<Box<Stmt>> },
    While { condition: Expr, body: Box<Stmt> },
    Expression(Expr),
    Print(Expr),
    Block(Vec<Stmt>),
    Variable { name: Token, initializer: Option<Expr> },
}

pub fn print_statement(statement: &Stmt) -> String {
    match statement {
        Stmt::Return(value) => match value {
            Some(expr) => format!("(ibalik {})", print(expr)),
            None => "(ibalik)".to_string(),
        },
        Stmt::Function { name, parameters, body } => {
            let names: Vec<&str> = parameters.iter().map(|parameter| parameter.lexeme.as_str()).collect();

            let block = print_statement(&Stmt::Block(body.clone()));

            format!("(gawa {} ({}) {})", name.lexeme, names.join(" "), block)
        }
        Stmt::If { condition, then_branch, else_branch } => {
            let branch = print_statement(then_branch);

            match else_branch {
                Some(other) => format!("(kung {} {} (kundi {}))", print(condition), branch, print_statement(other)),
                None => format!("(kung {} {})", print(condition), branch),
            }
        }
        Stmt::While { condition, body } => {
            format!("(habang {} {})", print(condition), print_statement(body))
        }
        Stmt::Block(statements) => {
            let children: Vec<String> = statements.iter().map(print_statement).collect();
            if children.is_empty() {
                "(block)".to_string()
            } else {
                format!("(block {})", children.join(" "))
            }
        }
        Stmt::Expression(expr) => print(expr),
        Stmt::Print(expr) => format!("(ipakita {})", print(expr)),
        Stmt::Variable { name, initializer } => {
            match initializer {
                Some(expr) => format!("(itakda {} {})", name.lexeme, print(expr)),
                None => format!("(itakda {})", name.lexeme),
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum Expr {
    Call { callee: Box<Expr>, paren: Token, arguments: Vec<Expr> },
    Literal(Value),
    Variable(Token),
    Assign { name: Token, value: Box<Expr> },
    Unary { operator: Token, right: Box<Expr> },
    Binary { left: Box<Expr>, operator: Token, right: Box<Expr> },
    Grouping(Box<Expr>),
}

pub fn print(expr: &Expr) -> String {
    match expr {
        Expr::Call { callee, arguments, .. } => {
            let mut parts = vec![print(callee)];

            for argument in arguments {
                parts.push(print(argument));
            }

            format!("(call {})", parts.join(" "))
        }
        Expr::Variable(name) => name.lexeme.clone(),
        Expr::Assign { name, value } => format!("(= {} {})", name.lexeme, print(value)),
        Expr::Literal(value) => match value {
            Value::String(s) => format!("{:?}", s),
            other => other.to_string(),
        },
        Expr::Unary { operator, right } => {
            format!("({} {})", operator.lexeme, print(right))
        }
        Expr::Binary { left, operator, right } => {
            format!("({} {} {})", operator.lexeme, print(left), print(right))
        }
        Expr::Grouping(inner) => {
            format!("(group {})", print(inner))
        }
    }
}
