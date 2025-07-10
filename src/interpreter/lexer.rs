
#[derive(Debug, Clone)]
pub enum Lexem{
    Number(f64),
    String(String),
    Identifier(String),
    Operator(String),
    Keyword(String),
    Fn(String),
    LPar,
    RPar,
    Comma,
}

pub struct Lexer{
    input: Vec<char>,
    pos: usize,
}

impl Lexer{
    pub fn new(input: &str) -> Lexer{
        Lexer { input:input.chars().collect(), pos: 0 }
    }

    pub fn lex(&mut self) -> Vec<Lexem>{
        let mut lexems: Vec<Lexem> = Vec::new();

        while self.in_bounds(){
            match self.curr_char() {
                c if c.is_whitespace() => self.pos += 1,
                
                c if c.is_digit(10) || c == '.' => lexems.push(self.read_number()),
                
                c if c.is_alphabetic() || c == '_' => lexems.push(self.read_identifier()),
                
                '"' | '\'' => { lexems.push(self.parse_string()); }

                '(' => { lexems.push(Lexem::LPar); self.pos += 1; }
                ')' => { lexems.push(Lexem::RPar); self.pos += 1; }
                ',' => { lexems.push(Lexem::Comma); self.pos += 1; }
                
                _ => lexems.push(self.read_operator()),
            }
        }

        lexems
    }

    fn read_number(&mut self) -> Lexem{
        let mut num_str = String::new();

        while self.in_bounds() {
            let c = self.input[self.pos];

            if c.is_numeric() || c == '.' {
                num_str.push(c);
                self.pos += 1
            } else {
                break;
            }
        }

        Lexem::Number(num_str.parse().unwrap())
    }

    fn read_operator(&mut self) -> Lexem{
        let mut op = String::new();
        let c = self.curr_char();

        op.push(c);
        self.pos += 1;

        if self.in_bounds(){
            let next_c = self.curr_char();

            match (c, next_c) {
                ('=', '=') | ('>', '=')|('<', '=')| ('!', '=') => {
                    op.push(next_c);
                    self.pos += 1
                }
                _ => ()
            }
        }

        Lexem::Operator(op)
    }
    
    fn read_identifier(&mut self) -> Lexem{
        let mut identifier = String::new();

        while self.in_bounds(){
            let c = self.curr_char();

            if c.is_alphabetic() || c == '_' || c.is_numeric(){
                identifier.push(c);
                self.pos += 1
            } else {
                break;
            }
        }

        match identifier.as_str() {
            "take" | "where" | "group_by" => Lexem::Keyword(identifier),
            "sum" | "avg" | "max" => Lexem::Fn(identifier),
            _ => Lexem::Identifier(identifier)
        }
    }

    fn parse_string(&mut self) -> Lexem{
        let mut s = String::new();
        let c = self.curr_char();

        self.pos += 1;

        while self.in_bounds(){
            let next_c = self.curr_char();

            if c != next_c{
                s.push(next_c);
                self.pos += 1;
            } else {
                self.pos += 1;
                break;
            }
        }

        Lexem::String(s)
    }
    
    fn in_bounds(&self) -> bool{
        self.pos < self.input.len()
    }

    fn curr_char(&self) -> char{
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