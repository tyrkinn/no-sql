use crate::interpreter::{lexem::Lexem, parser::ParsingError};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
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
}

impl Expression {
    pub fn extract_identifiers(&self) -> Vec<String> {
        let mut identifiers: HashSet<String> = HashSet::new();

        match self {
            Expression::Number(_) | Expression::String(_) | Expression::Boolean(_) => (),
            Expression::FunctionCall {
                function_name: _,
                arguments,
            } => {
                identifiers.extend(&mut arguments.iter().flat_map(|e| e.extract_identifiers()));
            }
            Expression::Binary {
                left,
                right,
                operator: _,
            } => {
                identifiers.extend(left.extract_identifiers());
                identifiers.extend(right.extract_identifiers());
            }
            Expression::Unary { operator: _, right } => {
                identifiers.extend(right.extract_identifiers());
            }
            Expression::Take {
                columns,
                where_cond: _,
                group_by: _,
            } => {
                identifiers.extend(columns.iter().flat_map(|e| e.extract_identifiers()));
            }
            Expression::Identifier(i) => {
                identifiers.insert(i.to_string());
            }
        }

        return identifiers.iter().map(|v| v.to_string()).collect();
    }

    pub fn apply_context(&self, context: HashMap<String, Expression>) -> Expression {
        match self {
            Expression::Number(_) => self.clone(),
            Expression::String(_) => self.clone(),
            Expression::Boolean(_) => self.clone(),
            Expression::FunctionCall {
                function_name,
                arguments,
            } => Self::FunctionCall {
                function_name: function_name.to_string(),
                arguments: arguments
                    .iter()
                    .map(|e| e.apply_context(context.clone()))
                    .collect(),
            },
            Expression::Binary {
                left,
                right,
                operator,
            } => Self::Binary {
                left: Box::new(left.apply_context(context.clone())),
                right: Box::new(right.apply_context(context)),
                operator: operator.clone(),
            },
            Expression::Unary { operator, right } => Self::Unary {
                operator: operator.clone(),
                right: Box::new(right.apply_context(context)),
            },
            Expression::Take {
                columns,
                where_cond,
                group_by,
            } => Expression::Take {
                columns: columns.clone(),
                group_by: group_by.clone(),
                where_cond: where_cond
                    .as_ref()
                    .map(|w| Box::new(w.apply_context(context))),
            },
            Expression::Identifier(name) => {
                if let Some(val) = context.get(name) {
                    return val.clone();
                }
                return self.clone();
            }
        }
    }

    pub fn extract_filter(self) -> Option<Expression> {
        match self {
            Self::Take {
                columns: _,
                where_cond: Some(cond),
                group_by: _,
            } => Some(*cond),
            _ => None,
        }
    }

    pub fn execute(self) -> Result<Expression, ParsingError> {
        match self {
            Self::Number(_) => Ok(self),
            Self::String(_) => Ok(self),
            Self::Boolean(_) => Ok(self),
            Self::FunctionCall {
                function_name: _,
                arguments: _,
            } => todo!(),
            Self::Binary {
                left,
                right,
                operator,
            } => match (operator.clone(), *left.clone(), *right.clone()) {
                (Lexem::SLASH, Self::Number(x), Self::Number(y)) => Ok(Self::Number(x / y)),
                (Lexem::STAR, Self::Number(x), Self::Number(y)) => Ok(Self::Number(x * y)),
                (Lexem::MINUS, Self::Number(x), Self::Number(y)) => Ok(Self::Number(x - y)),
                (Lexem::PLUS, Self::Number(x), Self::Number(y)) => Ok(Self::Number(x + y)),
                (Lexem::GT, Self::Number(x), Self::Number(y)) => Ok(Self::Boolean(x > y)),
                (Lexem::GTE, Self::Number(x), Self::Number(y)) => Ok(Self::Boolean(x >= y)),
                (Lexem::LT, Self::Number(x), Self::Number(y)) => Ok(Self::Boolean(x < y)),
                (Lexem::LTE, Self::Number(x), Self::Number(y)) => Ok(Self::Boolean(x <= y)),
                (Lexem::EQ, Self::Number(x), Self::Number(y)) => Ok(Self::Boolean(x == y)),
                (Lexem::EQ, Self::String(x), Self::String(y)) => Ok(Self::Boolean(x == y)),
                (Lexem::EQ, Self::Boolean(x), Self::Boolean(y)) => Ok(Self::Boolean(x == y)),
                (Lexem::NEQ, Self::Number(x), Self::Number(y)) => Ok(Self::Boolean(x != y)),
                (Lexem::NEQ, Self::String(x), Self::String(y)) => Ok(Self::Boolean(x != y)),
                (Lexem::NEQ, Self::Boolean(x), Self::Boolean(y)) => Ok(Self::Boolean(x != y)),
                (Lexem::AND, Self::Boolean(x), Self::Boolean(y)) => Ok(Self::Boolean(x && y)),
                (Lexem::OR, Self::Boolean(x), Self::Boolean(y)) => Ok(Self::Boolean(x || y)),
                (
                    operator,
                    Self::Binary { .. } | Self::Unary { .. },
                    Self::Binary { .. } | Self::Unary { .. },
                ) => Self::Binary {
                    left: Box::new(left.execute()?),
                    right: Box::new(right.execute()?),
                    operator: operator,
                }
                .execute(),
                (operator, _, _) => Err(ParsingError::Unexpected(operator)),
            },
            Expression::Unary { operator, right } => match (operator.clone(), *right) {
                (Lexem::BANG, Self::Boolean(x)) => Ok(Self::Boolean(!x)),
                (Lexem::MINUS, Self::Number(x)) => Ok(Self::Number(-x)),
                _ => Err(ParsingError::Unexpected(operator)),
            },
            Expression::Take {
                columns: _,
                where_cond: _,
                group_by: _,
            } => todo!(),
            Expression::Identifier(_) => todo!(),
        }
    }
}

fn expr_vec_to_string(v: &Vec<Expression>) -> String {
    v.iter()
        .map(|e| e.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

impl ToString for Expression {
    fn to_string(&self) -> String {
        match self {
            Expression::Number(n) => n.to_string(),
            Expression::String(s) => format!("\"{s}\""),
            Expression::Boolean(b) => b.to_string(),
            Expression::FunctionCall {
                function_name,
                arguments,
            } => format!("({function_name} {})", expr_vec_to_string(arguments)),
            Expression::Binary {
                left,
                right,
                operator,
            } => format!(
                "({} {} {})",
                operator.to_string(),
                left.to_string(),
                right.to_string()
            ),
            Expression::Unary { operator, right } => {
                format!("({} {})", operator.to_string(), right.to_string())
            }
            Expression::Take {
                columns,
                where_cond: None,
                group_by: None,
            } => format!("(take [{}])", expr_vec_to_string(columns)),
            Expression::Take {
                columns,
                where_cond: Some(where_cond),
                group_by: None,
            } => format!(
                "(take [{}] :where {})",
                expr_vec_to_string(columns),
                where_cond.to_string()
            ),
            Expression::Take {
                columns,
                where_cond: None,
                group_by: Some(group_by),
            } => format!(
                "(take [{}] :group_by {})",
                expr_vec_to_string(columns),
                expr_vec_to_string(group_by)
            ),
            Expression::Take {
                columns,
                where_cond: Some(where_cond),
                group_by: Some(group_by),
            } => format!(
                "(take [{}] :where {} :group_by [{}])",
                expr_vec_to_string(columns),
                where_cond.to_string(),
                expr_vec_to_string(group_by)
            ),
            Expression::Identifier(i) => i.to_string(),
        }
    }
}
