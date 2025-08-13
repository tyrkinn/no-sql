use std::process::exit;

#[derive(Debug, Clone)]
pub enum Lexem {
    Number(f64),
    String(String),
    Identifier(String),
    Operator(String),
    Keyword(String),
    Take,
    Where,
    GroupBy,
    Fn(String),
    LPar,
    RPar,
    Comma,
    EOF,
    True,
    False,

    BANG,
    SLASH,
    STAR,
    MINUS,
    PLUS,
    GT,
    GTE,
    LT,
    LTE,
    EQ,
    NEQ,
    AND,
    OR,
}

pub struct Lexer {
    input: Vec<char>,
    pos: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Lexer {
        Lexer {
            input: input.chars().collect(),
            pos: 0,
        }
    }

    pub fn lex(&mut self) -> Vec<Lexem> {
        let mut lexems: Vec<Lexem> = Vec::new();

        while self.in_bounds() {
            match self.curr_char() {
                c if c.is_whitespace() => self.next(),

                c if c.is_digit(10) || c == '.' => lexems.push(self.read_number()),

                c if c.is_alphabetic() || c == '_' => lexems.push(self.read_identifier()),

                '"' | '\'' => {
                    lexems.push(self.parse_string());
                }

                '(' => {
                    lexems.push(Lexem::LPar);
                    self.next()
                }
                ')' => {
                    lexems.push(Lexem::RPar);
                    self.next()
                }
                ',' => {
                    lexems.push(Lexem::Comma);
                    self.next()
                }

                _ => lexems.push(self.read_operator()),
            }
        }

        lexems.push(Lexem::EOF);
        lexems
    }

    fn read_number(&mut self) -> Lexem {
        let mut num_str = String::new();

        while self.in_bounds() {
            let c = self.input[self.pos];

            if c.is_numeric() || c == '.' {
                num_str.push(c);
                self.next();
            } else {
                break;
            }
        }

        Lexem::Number(num_str.parse().unwrap())
    }

    fn read_operator(&mut self) -> Lexem {
        let mut op = String::new();
        while self.in_bounds() && self.is_operator() {
            op.push(self.curr_char());
            self.next();
        }

        match op.as_str() {
            "==" => return Lexem::EQ,
            "&&" => return Lexem::AND,
            "||" => return Lexem::OR,
            "!=" => return Lexem::NEQ,
            ">=" => return Lexem::GTE,
            "<=" => return Lexem::LTE,
            "<" => return Lexem::LT,
            ">" => return Lexem::GT,
            "-" => return Lexem::MINUS,
            "+" => return Lexem::PLUS,
            "*" => return Lexem::STAR,
            "/" => return Lexem::SLASH,
            "!" => return Lexem::BANG,
            _ => {
                eprintln!(
                    "Tokenizer error: unexpected operator \"{}\" at {}",
                    op, self.pos
                );
                exit(1)
            }
        }
    }

    fn read_identifier(&mut self) -> Lexem {
        let mut identifier = String::new();

        while self.in_bounds() {
            let c = self.curr_char();

            if c.is_alphabetic() || c == '_' || c.is_numeric() {
                identifier.push(c);
                self.next();
            } else {
                break;
            }
        }

        match identifier.as_str() {
            "take" => Lexem::Take,
            "where" => Lexem::Where,
            "group_by" => Lexem::GroupBy,
            "sum" | "avg" | "max" => Lexem::Fn(identifier),
            "true" => Lexem::True,
            "false" => Lexem::False,
            _ => Lexem::Identifier(identifier),
        }
    }

    fn parse_string(&mut self) -> Lexem {
        let mut s = String::new();
        let c = self.curr_char();

        self.next();

        while self.in_bounds() {
            let next_c = self.curr_char();

            if c != next_c {
                s.push(next_c);
                self.next();
            } else {
                self.next();
                break;
            }
        }

        Lexem::String(s)
    }

    fn next(&mut self) {
        self.pos += 1
    }

    fn back(&mut self) {
        self.pos -= 1
    }

    fn in_bounds(&self) -> bool {
        self.pos < self.input.len()
    }

    fn is_operator(&self) -> bool {
        match self.curr_char() {
            '=' | '!' | '-' | '+' | '*' | '/' | '&' | '|' | '<' | '>' => true,
            _ => false,
        }
    }

    fn curr_char(&self) -> char {
        self.input[self.pos]
    }
}

#[cfg(test)]
mod lexer_test {
    use super::*;

    #[test]
    fn test_lexer() {
        let mut lexer = Lexer::new("take sum(col),col2,col3 where (col == '78' or col == 52) and col2 > 52 group_by col,col2");
        print!("{:?}", lexer.lex())
    }
}
