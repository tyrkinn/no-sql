use std::{
    fs::File,
    io::{BufReader, Lines},
    iter::zip,
    vec,
};

use crate::parser::types;

pub struct Parser<'a> {
    batch_size: usize,
    rules: Vec<types::Col>,
    lines: Lines<&'a mut BufReader<File>>,
}

impl<'a> Parser<'a> {
    pub fn new(
        batch_size: usize,
        lines: Lines<&'a mut BufReader<File>>,
        rules: Vec<types::Col>,
    ) -> Parser<'a> {
        Parser {
            batch_size: batch_size,
            lines: lines,
            rules: rules,
        }
    }

    pub fn drop() {}
}

impl<'a> Iterator for Parser<'a> {
    type Item = types::Data;

    fn next(&mut self) -> Option<Self::Item> {
        let mut parsed_data = types::Data::new(vec![], vec![]);

        for line in self.lines.by_ref().take(self.batch_size) {
            if line.is_err() {
                return Option::None;
            }

            let row = line
                .unwrap()
                .split(",")
                .map(|v| -> types::Type { types::Type::new(v).unwrap() })
                .collect();
            parsed_data.push_row(row);
        }

        if parsed_data.rows.len() == 0 {
            return Option::None;
        }

        parsed_data.cols = self.rules.to_vec();
        Option::Some(parsed_data)
    }
}
pub fn get_rules<'a>(lines: Lines<BufReader<File>>) -> Vec<types::Col> {
    let s: Vec<Result<String, _>> = lines.take(2).collect();
    let mut rules: Vec<types::Col> = vec![];

    if s.iter().count() < 2 {
        return vec![];
    }

    let names = s[0].as_ref().unwrap().split(",");
    let values = s[1].as_ref().unwrap().split(",");

    for (name, value) in zip(names, values) {
        rules.push(types::Col {
            name: String::from(name),
            type_rule: types::Type::new(value).unwrap(),
        });
    }

    rules
}

