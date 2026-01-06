use crate::csv::types::Type;

pub fn sum(data: Vec<&Type>) -> i32 {
    data.iter()
        .map(|x| -> i32 {
            match x {
                Type::Int(i) => *i,
                _ => 0,
            }
        })
        .sum::<i32>()
}
