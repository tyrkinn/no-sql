use std::{fs::{File}, io::{BufRead, BufReader, Read}};

use crate::parser::{parser::get_rules};

pub mod parser;
pub mod interpreter;

fn main() {
    let f = File::open("./example.csv".to_string()).expect("file not found");
    let f2 = File::open("./example.csv".to_string()).expect("file not found");
    let mut line_reader = BufReader::new(f);
    let rule_reader = BufReader::new(f2);
    let lines = line_reader.by_ref().lines();
    // println!("{}, {}", lines.count(), rule_reader.lines().count());
    
    let rules = get_rules(rule_reader.lines());

    let parser = parser::parser::Parser::new( 10, lines, rules);

    let res:i32 = parser
    .into_iter()
    .map(|x| -> i32 {
        interpreter::fns::sum(x.col_values("Age".to_string()).unwrap())
    }).sum();
    
    println!("res: {}", res)
    // for row in parser.into_iter().map_while(Option::Some){
    //     println!(" {} ", row);
    // }
}
