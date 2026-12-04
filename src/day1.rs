use std::arch::aarch64::int16x4_t;
use std::collections::HashMap;
use std::iter::Map;
use utils::read_file;
use crate::utils::utils;
use crate::utils::utils::read_lines;

pub fn main() {
    let file = read_lines("input1_day1.txt").unwrap();
    let mut scores: HashMap<i32, i32> = HashMap::new();
    for line in file {
        let l = line.parse().unwrap();
        if scores.contains_key(&l) {
            let value = scores.get(&l).unwrap() + 1;
            scores.insert(l, value);
        } else {
            scores.insert(l, 1);
        }
    }
    let mut max_scores_vec: Vec<i32> = Vec::new();
    let mut min_scores_vec: Vec<i32> = Vec::new();

    for _ in 0..3 {
        let max_key = find_max(&scores);
        if let Some(key) = max_key {
            scores.remove(&key);
            max_scores_vec.push(key);
        }

        let min_key = find_min(&scores);
        if let Some(key) = min_key {
            scores.remove(&key);
            min_scores_vec.push(key);
        }
    }

    print!("Max scores: {:?}\n", max_scores_vec);
    let multi = max_scores_vec.iter().map(|v| *v).product::<i32>();
    print!("Product of max scores: {}\n", multi);

    println!("Min scores: {:?}\n", min_scores_vec);
    let multi_min = min_scores_vec.iter().map(|v| *v).product::<i32>();
    print!("Product of min scores: {}\n", multi_min);
}

fn find_max(scores: &HashMap<i32, i32>) -> Option<i32> {
    scores
        .iter()
        .max_by(|a, b| a.1.cmp(b.1))
        .map(|(key, _value)| *key)
}

fn find_min(scores: &HashMap<i32, i32>) -> Option<i32> {
    scores
        .iter()
        .min_by(|a, b| a.1.cmp(b.1))
        .map(|(key, _value)| *key)
}