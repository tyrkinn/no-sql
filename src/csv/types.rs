use core::str;
use std::collections::HashMap;
use std::collections::HashSet;
use std::fmt;
use std::fmt::Display;
use std::vec;

use chrono::NaiveDate;
use regex::Regex;

use crate::interpreter::expression::Expression;

#[derive(Clone, Debug)]
pub struct Col {
    pub name: String,
    pub type_rule: Type,
}

pub struct Data {
    pub cols: Vec<Col>,
    pub rows: Vec<Vec<Type>>,
}

#[derive(Clone, Debug)]
pub enum Type {
    Str(String),
    Int(i32),
    Float(f32),
    Date(NaiveDate),
    Arr(Vec<Type>),
    Empty,
}

pub type Row = HashMap<String, Type>;

impl Type {
    pub fn to_expr(&self) -> Expression {
        match self {
            Type::Str(s) => Expression::String(s.to_string()),
            Type::Int(n) => Expression::Number(*n as f64),
            Type::Float(n) => Expression::Number(*n as f64),
            Type::Date(naive_date) => Expression::String(naive_date.to_string()),
            Type::Arr(_) => todo!(),
            Type::Empty => Expression::Number(0.),
        }
    }
}

impl Data {
    pub fn new(cols: Vec<Col>, rows: Vec<Vec<Type>>) -> Data {
        Data { cols, rows }
    }

    pub fn push_row(&mut self, row: Vec<Type>) {
        self.rows.push(row);
    }

    pub fn col_idx(&self, name: String) -> Option<usize> {
        for (i, v) in self.cols.iter().enumerate() {
            if v.name == name {
                return Option::Some(i);
            }
        }

        Option::None
    }

    pub fn col_values(&self, name: String) -> Option<Vec<&Type>> {
        let idx = self.col_idx(name);
        if idx.is_none() {
            return Option::None;
        }
        let idx = idx.unwrap();

        let res: Vec<&Type> = self
            .rows
            .iter()
            .filter_map(|x: &Vec<Type>| -> Option<&Type> {
                if x.len() - 1 < idx {
                    return None;
                }

                Some(&x[idx])
            })
            .collect();

        Option::Some(res)
    }
}

impl fmt::Display for Data {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let rows: Vec<String> = self
            .rows
            .iter()
            .flatten()
            .map(|x| -> String { x.stringify() })
            .collect();
        let rules: Vec<String> = self
            .cols
            .iter()
            .map(|x| -> String { format!("name: {}\nvalue: {}", x.name, x.type_rule.stringify()) })
            .collect();
        write!(f, "(\n{}, {})", rows.join(","), rules.join(","))
    }
}

impl Type {
    pub fn new(s: &str) -> Option<Type> {
        s.parse::<f32>()
            .ok()
            .map(Type::Float)
            .or(s.parse::<i32>().ok().map(Type::Int))
            .or(NaiveDate::parse_from_str(s, "%Y-%m-%d")
                .ok()
                .map(Type::Date))
            .or(Some(Type::Str(String::from(s))))
    }

    pub fn eq_type(&self, b: &Type) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(b)
    }

    pub fn eq_value(&self, b: &Type) -> bool {
        if !self.eq_type(b) {
            return false;
        }

        self.stringify() == b.stringify()
    }

    pub fn stringify(&self) -> String {
        match self {
            Type::Str(i) => i.to_string(),
            Type::Int(i) => i.to_string(),
            Type::Float(i) => i.to_string(),
            Type::Arr(_) => todo!(),
            Type::Date(d) => d.to_string(),
            Type::Empty => todo!(),
        }
    }

    pub fn drop() {}
}

impl Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Type::Str(i) => i.to_string(),
            Type::Int(i) => i.to_string(),
            Type::Float(i) => i.to_string(),
            Type::Arr(_) => todo!(),
            Type::Date(d) => d.to_string(),
            Type::Empty => "-".to_string(),
        };
        f.write_str(&s)
    }
}

fn is_arr(v: &str) -> bool {
    v.starts_with("[") && v.ends_with("]")
}

pub fn parse_str(s: &str) -> Type {
    let parsed = s.parse::<f32>();
    if parsed.is_ok() {
        return Type::Float(parsed.unwrap());
    }

    let parsed = s.parse::<i32>();
    if parsed.is_ok() {
        return Type::Int(parsed.unwrap());
    }

    let parsed = NaiveDate::parse_from_str(s, "%Y-%m-%d");
    if parsed.is_ok() {
        return Type::Date(parsed.unwrap());
    }

    Type::Empty
}

fn parse_arr(s: &str) -> Option<Type> {
    let re = Regex::new(r"\[|\]").expect("Invalid Regex");
    let s = re.replace_all(s, "");
    let splitted: Vec<&str> = s.split(",").collect();
    let arr_len = splitted.len();

    if arr_len == 0 {
        return Option::Some(Type::Arr(vec![Type::Empty]));
    }

    let mut parsed: Vec<Type> = Vec::with_capacity(arr_len);
    let first_found_type = parse_str(splitted[0]);

    for el in splitted {
        let parsed_str = parse_str(el);
        if !(std::mem::discriminant(&parsed_str) == std::mem::discriminant(&first_found_type)) {
            return Option::None;
        }

        parsed.push(parsed_str);
    }

    Option::Some(Type::Arr(parsed))
}
