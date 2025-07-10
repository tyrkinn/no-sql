use crate::interpreter::lexer::Lexem;
use crate::interpreter::lexer::Lexer;
#[derive(Debug)]
pub enum Expression{
    Number(f64),
    String(String),
    Cond{
        left: Box<Expression>,
        right: Box<Expression>,
        operator: String,
    },
    Keyword{
      name: String,
      args: Vec<Expression>,
    },
    Fn{
      name: String,
      args: Vec<Expression>  
    },
    Composite(Vec<Expression>)
}

#[derive(Debug)]
pub struct Parser{
    lexems: Vec<Lexem>,
    pos: usize
}

impl Parser{
  pub fn new(lexems: Vec<Lexem>) -> Parser{
    Parser { lexems: lexems, pos: 0 }
  }

  pub fn parse(&mut self) -> Expression{
    let lexem = self.curr_lexem();

    match lexem {
      Lexem::Keyword(_) => self.parse_keyword(),
      _ => panic!("query should start with keyword")
    }
  }

  pub fn parse_keyword(&mut self) -> Expression{
    
  }
  fn in_bounds(&self) -> bool{
    self.pos < self.lexems.len()
  }

  fn curr_lexem(&self) -> Lexem{
    self.lexems[self.pos].clone()
  }
  // take col where col == 1
  // fn(fn(data, conds), cols)
}

#[cfg(test)]
mod lexer_test {
    use super::*;

    #[test]
    fn test_parser() {
        let mut lexer = Lexer::new("take sum(col),col2,col3 where (col == '78' or col == 52) and col2 > 52 group_by col,col2");
        let mut parser = Parser::new(lexer.lex());
        println!("{:?}", parser.parse())
    }
}