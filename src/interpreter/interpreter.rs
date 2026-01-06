use crate::csv::types;

pub struct Interpreter {
    query: String,
}

impl Interpreter {
    pub fn new(query: String) -> Interpreter {
        Interpreter { query }
    }

    pub fn parse_comands(&self) -> Vec<Command> {
        vec![]
    }
}
pub enum Command {
    Select(Vec<String>),
    Where(Vec<String>),
    GroupBy(Vec<String>),
}

pub struct Condition<T> {
    condition_type: ConditionType,
    left: T,
    right: T,
}

impl Condition<types::Type> {
    pub fn new(
        condition_type: ConditionType,
        left: types::Type,
        right: types::Type,
    ) -> Condition<types::Type> {
        Condition {
            condition_type,
            left,
            right,
        }
    }

    pub fn to_predicate(&self) -> impl Fn(&types::Type, &types::Type) -> bool {
        match self.condition_type {
            ConditionType::Eq => |x: &types::Type, y: &types::Type| -> bool { x.eq_value(y) },
            ConditionType::NotEq => |x: &types::Type, y: &types::Type| -> bool { !x.eq_value(y) },
            _ => todo!(),
        }
    }
}
pub enum ConditionType {
    Eq,
    In,
    NotEq,
    NotIn,
    Greater,
    Less,
    GreaterOrEqual,
    LessOrEqual,
}
