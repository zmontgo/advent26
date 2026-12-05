use std::collections::HashMap;

use common::Input;

pub fn solve(input: &Input) -> String {
  let mut numbers: HashMap<&str, usize> = HashMap::new();

  for line in input.lines() {
    let num = line.trim();

    numbers.entry(num).and_modify(|i| *i += 1).or_insert(1);
  }

  let mut sorted: Vec<(&&str, &usize)> = numbers.iter().collect();

  sorted.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));

  let first_total = sorted
    .iter()
    .take(3)
    .map(|(string_num, _count)| string_num.parse::<usize>().unwrap())
    .fold(1, |acc, num| acc * num);

  let last_total = sorted
    .iter()
    .rev()
    .take(3)
    .map(|(string_num, _count)| string_num.parse::<usize>().unwrap())
    .fold(1, |acc, num| acc * num);

  format!("First total: {first_total}\nLast total: {last_total}")
}
