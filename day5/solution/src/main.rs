use std::collections::HashSet;
use std::fs;
use std::io::{self, Read};

#[derive(Debug, Clone)]
enum Button {
    Append(String),
    Mul(u128),
    Div(u128),
    Replace(String, String),
    Oct,
    Bksp,
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split(|c| c == '[' || c == ']')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(|t| {
            if t == "oct" {
                Button::Oct
            } else if t == "bksp" {
                Button::Bksp
            } else if let Some(a) = t.strip_prefix('*') {
                Button::Mul(a.parse().unwrap())
            } else if let Some(a) = t.strip_prefix('/') {
                Button::Div(a.parse().unwrap())
            } else if let Some((a, b)) = t.split_once("->") {
                Button::Replace(a.to_string(), b.to_string())
            } else {
                Button::Append(t.to_string())
            }
        })
        .collect()
}

fn press(value: u128, button: &Button, limit: u128,) -> Option<u128> {
    let result = match button {
        Button::Append(a) => {
            if value == 0 {
                a.parse().ok()
            } else {
                format!("{value}{a}").parse().ok()
            }
        }
        Button::Mul(a) => value.checked_mul(*a),
        Button::Div(a) => Some(value / a),
        Button::Replace(a, b) => value.to_string().replace(a.as_str(), b).parse().ok(),
        Button::Oct => format!("{value:o}").parse().ok(),
        Button::Bksp => Some(value / 10),
    };

    result.filter(|&r| r <= limit)
}

fn reachable(buttons: &[Button], max_presses: Option<usize>, limit: u128) -> HashSet<u128> {
    let mut seen: HashSet<u128> = HashSet::from([0]);
    let mut frontier = vec![0u128];
    let mut presses = 0;


    while !frontier.is_empty() && max_presses.map_or(true, |m| presses < m) {
        presses += 1;
        let mut next = Vec::new();
        for &v in &frontier {
            for b in buttons {
                if let Some(n) = press(v, b, limit) {
                    if seen.insert(n) {
                        next.push(n);
                    }
                }
            }
        }
        frontier = next;
    }
    seen
}

fn main() {
    let text = fs::read_to_string("src/input.txt").unwrap();
    let buttons = parse(text.as_str());
    let sum: u128 = reachable(&buttons, Some(3), u128::MAX).iter().sum();
    let sum2: u128 = reachable(&buttons, None, 9999).iter().sum();
    println!("{sum}");
    println!("{sum2}");
}