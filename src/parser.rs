use crate::ast::{Expr, Program, Stmt};
use crate::token::{Token, TokenType, Value};

pub struct Parser {
    tokens: Vec<Token>,
    program: Program,
    current: usize,
    in_function: bool,
    pub had_error: bool,
}

pub struct ParseError;

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, program: Program { statements: Vec::new() }, current: 0, in_function: false, had_error: false }
    }

    // ---- six helpers, token-level equivalents of the scanner's ----

    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    fn previous(&self) -> &Token {
        &self.tokens[self.current - 1]
    }

    fn is_at_end(&self) -> bool {
        self.peek().token_type == TokenType::EOF
    }

    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    fn check(&self, token_type: &TokenType) -> bool {
        if self.is_at_end() {
            return false;
        }
        &self.peek().token_type == token_type
    }

    fn match_token(&mut self, types: &[TokenType]) -> bool {
        for t in types {
            if self.check(t) {
                self.advance();
                return true;
            }
        }
        false
    }

    fn consume(&mut self, token_type: TokenType, message: &str) -> Result<&Token, ParseError> {
        if self.check(&token_type) {
            Ok(self.advance())
        } else {
            Err(self.error(message))
        }
    }

    fn error(&mut self, message: &str) -> ParseError {
        let token = self.peek();
        if token.token_type == TokenType::EOF {
            eprintln!("[line {}] Error at end: {}", token.line, message);
        } else {
            eprintln!("[line {}] Error at '{}': {}", token.line, token.lexeme, message);
        }
        self.had_error = true;
        ParseError
    }

    // ---- grammar rules, so far: expression -> factor -> unary -> primary ----

    pub fn expression(&mut self) -> Result<Expr, ParseError> {
        self.assignment()
    }

    // Assignment has the lowest precedence and groups from the right.
    fn assignment(&mut self) -> Result<Expr, ParseError> {
        let expr = self.logic_or()?;
        if self.match_token(&[TokenType::EQUAL]) {
            let value = self.assignment()?;
            if let Expr::Variable(name) = expr {
                return Ok(Expr::Assign { name, value: Box::new(value) });
            }
            return Err(self.error("Invalid assignment target."));
        }
        Ok(expr)
    }

    // one left-associative level: operand ( operator operand )*
    fn binary_level(
        &mut self,
        operators: &[TokenType],                                            // which tokens this level handles
        next: fn(&mut Parser) -> Result<Expr, ParseError>,                  // the next-TIGHTER rule, as a function pointer
    ) -> Result<Expr, ParseError> {
        let mut expr = next(self)?;                                   // 1. left operand comes from the tighter rule

        while self.match_token(operators) {                           // 2. the ( operator operand )* loop
            let operator = self.previous().clone();                  
            let right = next(self)?;                                  // 3. right operand, again from the tighter rule
            // the tree built so far becomes the LEFT child: this is the left-associative fold
            expr = Expr::Binary {                                           // 5. the tree so far becomes the LEFT child
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn logic_or(&mut self) -> Result<Expr, ParseError> {
        self.binary_level(&[TokenType::OKAYA], Parser::logic_and)
    }

    fn logic_and(&mut self) -> Result<Expr, ParseError> {
        self.binary_level(&[TokenType::AT], Parser::equality)
    }

    fn equality(&mut self) -> Result<Expr, ParseError> {
        self.binary_level(&[TokenType::NOTEQUAL, TokenType::EQUALEQUAL], Parser::comparison)
    }

    fn comparison(&mut self) -> Result<Expr, ParseError> {
        self.binary_level(
            &[TokenType::GREATER, TokenType::GREATEREQUAL, TokenType::LESS, TokenType::LESSEQUAL],
            Parser::term,
        )
    }

    fn term(&mut self) -> Result<Expr, ParseError> {
        self.binary_level(&[TokenType::MINUS, TokenType::PLUS], Parser::factor)
    }

    fn factor(&mut self) -> Result<Expr, ParseError> {
        self.binary_level(&[TokenType::SLASH, TokenType::STAR, TokenType::MODULO], Parser::unary)
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        if self.match_token(&[TokenType::NOT, TokenType::MINUS]) {
            let operator = self.previous().clone();
            let right = self.unary()?; // recursive, so !!x and --5 work
            return Ok(Expr::Unary { operator, right: Box::new(right) });
        }
        self.call()
    }

    // Calls bind more tightly than unary operators and can be chained.
    fn call(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.primary()?;

        while self.match_token(&[TokenType::LPAREN]) {
            let mut arguments = Vec::new();

            if !self.check(&TokenType::RPAREN) {
                loop {
                    arguments.push(self.expression()?);

                    if !self.match_token(&[TokenType::COMMA]) {
                        break;
                    }
                }
            }

            let paren = self.consume(TokenType::RPAREN, "Expect ')' after arguments.")?.clone();

            expr = Expr::Call { callee: Box::new(expr), paren, arguments };
        }

        Ok(expr)
    }

    // program → statement* EOF
    pub fn parse_program(&mut self) -> Result<&Program, ParseError> {
        while !self.is_at_end() {
            match self.declaration() {
                Ok(statement) => self.program.statements.push(statement),
                Err(_) => self.synchronize(false), // error already printed by Parser::error
            }
        }
        if self.had_error {
            Err(ParseError)
        } else {
            Ok(&self.program)
        }
    }

    fn declaration(&mut self) -> Result<Stmt, ParseError> {
        if self.match_token(&[TokenType::IBALIK]) {
            if !self.in_function {
                return Err(self.error("Cannot return outside a function."));
            }

            let value = if self.check(&TokenType::SEMICOLON) {
                None
            } else {
                Some(self.expression()?)
            };

            self.consume(TokenType::SEMICOLON, "Expect ';' after return value.")?;

            return Ok(Stmt::Return(value));
        }

        if self.match_token(&[TokenType::GAWA]) {
            return self.function_declaration();
        }

        if self.match_token(&[TokenType::KUNG]) {
            return self.if_statement();
        }

        if self.match_token(&[TokenType::HABANG]) {
            return self.while_statement();
        }

        if self.match_token(&[TokenType::LCURLY]) {
            return Ok(Stmt::Block(self.block()?));
        }

        if self.match_token(&[TokenType::ITAKDA]) {
            let name = self.consume(TokenType::IDENTIFIER, "Expect variable name.")?.clone();
            let initializer = if self.match_token(&[TokenType::EQUAL]) {
                Some(self.expression()?)
            } else {
                None
            };
            self.consume(TokenType::SEMICOLON, "Expect ';' after variable declaration.")?;
            return Ok(Stmt::Variable { name, initializer });
        }

        let is_print = self.match_token(&[TokenType::IPAKITA]);
        let expr = self.expression()?;
        if is_print {
            self.consume(TokenType::SEMICOLON, "Expect ';' after print statement.")?;
            Ok(Stmt::Print(expr))
        } else {
            self.consume(TokenType::SEMICOLON, "Expect ';' after expression.")?;
            Ok(Stmt::Expression(expr))
        }
    }

    // The opening brace has already been consumed by the caller.
    fn block(&mut self) -> Result<Vec<Stmt>, ParseError> {
        let mut statements = Vec::new();

        while !self.is_at_end() && !self.check(&TokenType::RCURLY) {
            match self.declaration() {
                Ok(statement) => statements.push(statement),
                Err(_) => self.synchronize(true),
            }
        }

        self.consume(TokenType::RCURLY, "Expect '}' after block.")?;

        Ok(statements)
    }

    fn function_declaration(&mut self) -> Result<Stmt, ParseError> {
        let name = self.consume(TokenType::IDENTIFIER, "Expect function name.")?.clone();
        self.consume(TokenType::LPAREN, "Expect '(' after function name.")?;
        let mut parameters: Vec<Token> = Vec::new();

        if !self.check(&TokenType::RPAREN) {
            loop {
                let parameter = self.consume(TokenType::IDENTIFIER, "Expect parameter name.")?.clone();

                if parameters.iter().any(|existing| existing.lexeme == parameter.lexeme) {
                    return Err(self.error("Duplicate parameter name."));
                }

                parameters.push(parameter);

                if !self.match_token(&[TokenType::COMMA]) {
                    break;
                }
            }
        }

        self.consume(TokenType::RPAREN, "Expect ')' after parameters.")?;
        self.consume(TokenType::LCURLY, "Expect '{' before function body.")?;
        let previous = self.in_function;

        self.in_function = true;

        // Restore parser context even when a function body is malformed.
        let result = self.block();

        self.in_function = previous;

        let body = result?;

        Ok(Stmt::Function { name, parameters, body })
    }

    // Parse the inner branch first so kundi belongs to the nearest unmatched kung.
    fn if_statement(&mut self) -> Result<Stmt, ParseError> {
        self.consume(TokenType::LPAREN, "Expect '(' after 'kung'.")?;
        let condition = self.expression()?;
        self.consume(TokenType::RPAREN, "Expect ')' after condition.")?;
        let then_branch = Box::new(self.declaration()?);

        let else_branch = if self.match_token(&[TokenType::KUNDI]) {
            Some(Box::new(self.declaration()?))
        } else {
            None
        };

        Ok(Stmt::If { condition, then_branch, else_branch })
    }

    // The condition is stored as a tree so each iteration can evaluate it again.
    fn while_statement(&mut self) -> Result<Stmt, ParseError> {
        self.consume(TokenType::LPAREN, "Expect '(' after 'habang'.")?;
        let condition = self.expression()?;
        self.consume(TokenType::RPAREN, "Expect ')' after condition.")?;
        let body = Box::new(self.declaration()?);

        Ok(Stmt::While { condition, body })
    }

    // Keep a block's closing delimiter for its owner; otherwise always make progress.
    fn synchronize(&mut self, in_block: bool) {
        while !self.is_at_end() {
            if in_block && self.check(&TokenType::RCURLY) {
                return;
            }
            if self.check(&TokenType::ITAKDA) || self.check(&TokenType::IPAKITA)
                || self.check(&TokenType::LCURLY) || self.check(&TokenType::KUNG)
                || self.check(&TokenType::HABANG) || self.check(&TokenType::GAWA)
                || self.check(&TokenType::IBALIK) {
                return;
            }
            if self.advance().token_type == TokenType::SEMICOLON {
                return;
            }
        }
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        if self.match_token(&[TokenType::IDENTIFIER]) {
            return Ok(Expr::Variable(self.previous().clone()));
        }

        if self.match_token(&[TokenType::NUMBER, TokenType::STRING]) {
            // the scanner already built a typed Value on the token, so reuse it
            let value = self.previous().literal.clone().expect("literal token must carry a Value");
            return Ok(Expr::Literal(value));
        }

        if self.match_token(&[TokenType::TOTOO]) {
            return Ok(Expr::Literal(Value::Boolean(true)));
        }
        if self.match_token(&[TokenType::MALI]) {
            return Ok(Expr::Literal(Value::Boolean(false)));
        }
        if self.match_token(&[TokenType::WALA]) {
            return Ok(Expr::Literal(Value::Nil));
        }

        if self.match_token(&[TokenType::LPAREN]) {
            let expr = self.expression()?;                                          // a whole new expression inside
            self.consume(TokenType::RPAREN, "Expect ')' after expression.")?;
            return Ok(Expr::Grouping(Box::new(expr)));
        }

        Err(self.error("Expect expression."))
    }
}
