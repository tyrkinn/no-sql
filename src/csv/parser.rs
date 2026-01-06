use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader, Lines},
    iter::zip,
    vec,
};

use crate::{
    csv::types::{self, parse_str, Type},
    interpreter::expression::Expression,
};

#[derive(Debug)]
pub enum CsvParseError {
    InvalidCsv,
    EOF,
}

pub struct CsvParser<R: std::io::Read> {
    rules: Vec<types::Col>,
    cols: Vec<String>,
    filter: Option<Expression>,
    reader: BufReader<R>,
    current_line: String,
}

impl<R: std::io::Read> CsvParser<R> {
    pub fn row_to_string(&self, row: types::Row) -> String {
        self.cols
            .iter()
            .filter_map(|r| Some(row.get(r)?.to_string()))
            .collect::<Vec<_>>()
            .join(",")
    }
    pub fn header_string(&self) -> String {
        self.cols.join(",").to_string()
    }
    fn parse_rules(first: String, second: String) -> Vec<types::Col> {
        let pairs = first.split(",").zip(second.split(","));
        let mut cols = Vec::new();

        for (title, value) in pairs {
            cols.push(types::Col {
                name: title.to_string(),
                type_rule: parse_str(value),
            })
        }

        return cols;
    }

    fn parse_row(&mut self, line: String) -> Option<types::Row> {
        let mut row = HashMap::new();
        for (value, key) in line
            .split(",")
            .zip(self.rules.iter().map(|r| r.name.to_string()))
        {
            row.insert(key.to_string(), Type::new(&value).unwrap_or(Type::Empty));
        }
        Some(row)
    }

    pub fn new(
        read: R,
        filter: Option<Expression>,
        cols: Vec<String>,
    ) -> Result<CsvParser<R>, CsvParseError> {
        let mut titles = String::new();
        let mut reader = BufReader::new(read);
        reader
            .read_line(&mut titles)
            .map_err(|_| CsvParseError::InvalidCsv)?;

        let mut values = String::new();
        reader
            .read_line(&mut values)
            .map_err(|_| CsvParseError::InvalidCsv)?;

        let rules = Self::parse_rules(titles, values.clone());

        Ok(CsvParser::<R> {
            rules: rules,
            filter,
            cols,
            reader: reader,
            current_line: values,
        })
    }

    fn next_line(&mut self) -> Option<String> {
        let current = self.current_line.clone();
        self.current_line.clear();
        if let Err(..) | Ok(0) = self.reader.read_line(&mut self.current_line) {
            return None;
        }
        return Some(current);
    }
}

impl<R: std::io::Read> Iterator for CsvParser<R> {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(line) = self.next_line() {
            let row = self
                .parse_row(line)?
                .iter()
                .filter(|(k, _)| self.cols.contains(k))
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect();

            if let None = self.filter {
                return Some(self.row_to_string(row));
            }
            let context = row
                .iter()
                .map(|(s, v)| (s.to_string(), v.to_expr()))
                .collect();
            let expr = self.filter.clone()?.apply_context(context);
            let filter_res = expr.execute().ok()?;
            if let Expression::Boolean(true) = filter_res {
                return Some(self.row_to_string(row));
            }
        }
        return None;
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
