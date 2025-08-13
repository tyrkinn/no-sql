use crate::interpreter::lexer::Lexem;

fn variant_eq<T>(a: &T, b: &T) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}

#[derive(Debug)]
pub enum ParsingError {
    ExpectedToken(Lexem),
    Unexpected(Lexem),
    Unreachable,
}

#[derive(Debug)]
pub enum Expression {
    Number(f64),
    String(String),
    Boolean(bool),
    FunctionCall {
        function_name: String,
        arguments: Vec<Expression>,
    },
    Binary {
        left: Box<Expression>,
        right: Box<Expression>,
        operator: Lexem,
    },
    Unary {
        operator: Lexem,
        right: Box<Expression>,
    },
    Take {
        columns: Vec<Expression>,
        where_cond: Option<Box<Expression>>,
        group_by: Option<Vec<Expression>>,
    },
    Identifier(String),
    Fn {
        name: String,
        args: Vec<Expression>,
    },
}

#[derive(Debug)]
pub struct Parser {
    lexems: Vec<Lexem>,
    pos: usize,
}

impl Parser {
    pub fn new(lexems: Vec<Lexem>) -> Parser {
        Parser {
            lexems: lexems,
            pos: 0,
        }
    }

    pub fn parse(&mut self) -> Result<Expression, ParsingError> {
        self.expression()
    }

    fn expression(&mut self) -> Result<Expression, ParsingError> {
        self.take()
    }

    fn take(&mut self) -> Result<Expression, ParsingError> {
        if let Lexem::Take = self.peek() {
            self.advance();
            let mut columns = Vec::new();
            let mut where_expr = None;
            let mut group_by_expr = None;
            loop {
                let current = self.peek();
                match current {
                    Lexem::EOF => break,
                    Lexem::Comma => {
                        self.advance();
                    }
                    Lexem::Where => {
                        self.advance();
                        let next = self.expression()?;
                        where_expr = Some(Box::new(next));
                    }
                    Lexem::GroupBy => {
                        self.advance();
                        let args = self.comma_sep_till(Lexem::EOF, false)?;
                        group_by_expr = Some(args);
                    }
                    _ => {
                        let arg = self.expression()?;
                        columns.push(arg);
                    }
                }
            }
            return Ok(Expression::Take {
                columns: columns,
                where_cond: where_expr,
                group_by: group_by_expr,
            });
        }

        return self.bool_term();
    }

    fn bool_term(&mut self) -> Result<Expression, ParsingError> {
        let mut expr = self.equality()?;
        while let Lexem::AND | Lexem::OR = self.peek() {
            self.advance();
            let operator = self.prevoius();
            let right = self.equality()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                right: Box::new(right),
                operator: operator,
            };
        }
        return Ok(expr);
    }

    fn equality(&mut self) -> Result<Expression, ParsingError> {
        let mut expr = self.comparison()?;
        while let Lexem::NEQ | Lexem::EQ = self.peek() {
            self.advance();
            let operator = self.prevoius();
            let right = self.comparison()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                right: Box::new(right),
                operator: operator,
            };
        }
        return Ok(expr);
    }

    fn comparison(&mut self) -> Result<Expression, ParsingError> {
        let mut expr = self.term()?;
        while let Lexem::GT | Lexem::GTE | Lexem::LT | Lexem::LTE = self.peek() {
            self.advance();
            let operator = self.prevoius();
            let right = self.term()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                right: Box::new(right),
                operator: operator,
            };
        }
        return Ok(expr);
    }

    fn term(&mut self) -> Result<Expression, ParsingError> {
        let mut expr = self.factor()?;
        while let Lexem::MINUS | Lexem::PLUS = self.peek() {
            self.advance();
            let operator = self.prevoius();
            let right = self.factor()?;
            expr = Expression::Binary {
                left: Box::new(expr),
                right: Box::new(right),
                operator: operator,
            };
        }
        return Ok(expr);
    }

    fn factor(&mut self) -> Result<Expression, ParsingError> {
        let expr = self.unary()?;
        while let Lexem::SLASH | Lexem::STAR = self.peek() {
            self.advance();
            let operator = self.prevoius();
            let right = self.unary()?;
            return Ok(Expression::Binary {
                left: Box::new(expr),
                right: Box::new(right),
                operator: operator,
            });
        }
        return Ok(expr);
    }

    fn unary(&mut self) -> Result<Expression, ParsingError> {
        if let Lexem::BANG | Lexem::MINUS = self.peek() {
            self.advance();
            let operator = self.prevoius();
            let right = self.unary()?;
            return Ok(Expression::Unary {
                operator: operator,
                right: Box::new(right),
            });
        }
        return self.primary();
    }

    fn primary(&mut self) -> Result<Expression, ParsingError> {
        let tok = match self.peek() {
            Lexem::Number(n) => Ok(Expression::Number(n)),
            Lexem::String(s) => Ok(Expression::String(s)),
            Lexem::Identifier(i) => Ok(Expression::Identifier(i)),
            Lexem::True => Ok(Expression::Boolean(true)),
            Lexem::False => Ok(Expression::Boolean(false)),
            Lexem::LPar => {
                self.advance();
                let expr = self.expression()?;
                if let Lexem::RPar = self.peek() {
                    Ok(expr)
                } else {
                    return Err(ParsingError::ExpectedToken(Lexem::RPar));
                }
            }
            Lexem::Fn(fn_name) => self.parse_fn_call(fn_name),
            t => Err(ParsingError::Unexpected(t)),
        };
        self.advance();
        return tok;
    }

    fn parse_fn_call(&mut self, fn_name: String) -> Result<Expression, ParsingError> {
        self.advance();
        match self.peek() {
            Lexem::LPar => (),
            _ => return Err(ParsingError::ExpectedToken(Lexem::LPar)),
        }
        self.advance();
        let args = self.comma_sep_till(Lexem::RPar, true)?;
        return Ok(Expression::FunctionCall {
            function_name: fn_name,
            arguments: args,
        });
    }

    fn peek(&self) -> Lexem {
        return self.lexems[self.pos].clone();
    }

    fn advance(&mut self) -> Lexem {
        if self.is_end() {
            return Lexem::EOF;
        }
        self.pos += 1;
        return self.prevoius();
    }

    fn is_end(&self) -> bool {
        self.pos >= self.lexems.len() - 1
    }

    fn prevoius(&self) -> Lexem {
        self.lexems[self.pos - 1].clone()
    }

    fn comma_sep_till(
        &mut self,
        till: Lexem,
        eof_unexpected: bool,
    ) -> Result<Vec<Expression>, ParsingError> {
        let mut args = Vec::new();
        loop {
            match self.peek() {
                v if variant_eq(&v, &till) => break,
                Lexem::EOF => {
                    if eof_unexpected {
                        return Err(ParsingError::Unexpected(Lexem::EOF));
                    }
                    break;
                }
                Lexem::Comma => {
                    self.advance();
                    continue;
                }
                _ => {
                    let arg = self.expression()?;
                    args.push(arg);
                }
            }
        }

        return Ok(args);
    }
}

#[cfg(test)]
mod lexer_test {
    use super::*;
    use crate::interpreter::lexer::Lexer;

    #[test]
    fn test_parser() {
        let mut lexer = Lexer::new("take sum(col),col2,col3 where (col == '78' or col == 52) and col2 > 52 group_by col,col2");
        let mut parser = Parser::new(lexer.lex());
    }
}
