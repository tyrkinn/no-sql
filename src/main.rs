use std::fs::File;

use crate::{
    csv::parser::CsvParser,
    interpreter::{
        lexer::Lexer,
        parser::{Parser, ParsingError},
    },
};

pub mod csv;
pub mod interpreter;

fn main() -> Result<(), ParsingError> {
    let f = File::open("./example.csv".to_string()).expect("file not found");

    let source = r#"
    take ID, Name, Email where (ID * 3) < 10
    "#;
    let mut lexer = Lexer::new(source);
    let mut parser = Parser::new(lexer.lex());
    let tree = parser.parse()?;
    println!("{}", tree.to_string());
    let columns = tree.extract_identifiers();
    let filter = tree.clone().extract_filter();
    let parser = CsvParser::new(f, filter, columns).unwrap();

    println!("{}", parser.header_string());

    for v in parser {
        println!("{v}")
    }

    Ok(())
}
