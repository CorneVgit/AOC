use unwrap_infallible::UnwrapInfallible;

use crate::util::read_all;

fn get_input() -> Vec<String> {
    read_all::<String>("input_6")
        .into_iter()
        .map(UnwrapInfallible::unwrap_infallible)
        .collect()
}

#[must_use]
pub fn d6() -> (u64, u64) {
    let input = get_input();

    let numbers: Vec<Vec<u64>> = input[..input.len() - 1]
        .iter()
        .map(|row| {
            row.split_ascii_whitespace()
                .filter_map(|n| n.parse().ok())
                .collect()
        })
        .collect();

    let operators: Vec<&str> = input.last().unwrap().split_ascii_whitespace().collect();

    let r1 = (0..numbers[0].len()).fold(0, |acc, col| {
        acc + match operators[col] {
            "*" => numbers.iter().fold(1, |acc, row| acc * row[col]),
            "+" => numbers.iter().fold(0, |acc, row| acc + row[col]),
            _ => 0,
        }
    });

    let numbers: Vec<String> = (0..input[0].len())
        .map(|col| {
            input[..input.len() - 1]
                .iter()
                .map(|row| row.chars().collect())
                .fold(String::new(), |acc, row: Vec<char>| match row[col] {
                    ' ' => acc,
                    _ => acc + &row[col].to_string(),
                })
        })
        .collect();

    let operators: Vec<char> = input.last().unwrap().chars().collect();

    let mut r2 = 0;
    let mut res = 0;
    let mut cur_operator = ' ';
    let mut prev_operator = ' ';

    for (col, n) in numbers
        .iter()
        .enumerate()
        .filter(|(col, _)| !numbers[*col].is_empty())
    {
        if operators[col] != ' ' && prev_operator == ' ' {
            r2 += res;
            cur_operator = operators[col];

            match operators[col] {
                '*' => res = 1,
                '+' => res = 0,
                _ => (),
            }
        }

        match cur_operator {
            '*' => res *= n.parse::<u64>().unwrap(),
            '+' => res += n.parse::<u64>().unwrap(),
            _ => (),
        }

        prev_operator = operators[col];
    }

    (r1, r2 + res)
}
