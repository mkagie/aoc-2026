//! Command line executable for running part one and part two
use std::{collections::HashMap, time::Instant};

use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Input file
    #[arg(short)]
    input_file: String,

    #[command(subcommand)]
    part: Part,
}

#[derive(clap::Subcommand, Debug)]
enum Part {
    Part1,
    Part2,
}

fn main() {
    let args = Args::parse();

    // Read to a string
    let s = std::fs::read_to_string(args.input_file).expect("Failed to read file");

    let start = Instant::now();
    let answer = match args.part {
        Part::Part1 => part_one(&s),
        Part::Part2 => part_two(&s),
    };

    println!("{:?}", answer);
    println!("Completed in {:?}", start.elapsed());
}

/// Internal HashSet that counts the number of inputs
#[derive(Debug, Default)]
pub struct CountedHashSet {
    inner: HashMap<usize, usize>,
}
impl CountedHashSet {
    pub fn insert(&mut self, val: usize) {
        if let Some(n) = self.inner.get_mut(&val) {
            *n += 1;
        } else {
            self.inner.insert(val, 1);
        }
    }

    /// Get the n most common values
    pub fn get_n_most_common(&self, n: usize, least_common: bool) -> Vec<(usize, usize)> {
        // Convert to (number, count)
        let mut entries: Vec<(usize, usize)> = self.inner.iter().map(|(k, v)| (*k, *v)).collect();
        entries.sort_by_key(|a| a.1);
        if !least_common {
            entries.reverse();
        }
        entries[..n].to_vec()
    }
}

fn part_one(s: &str) -> usize {
    let mut hash = CountedHashSet::default();
    for line in s.lines() {
        hash.insert(line.parse().unwrap());
    }
    hash.get_n_most_common(3, false)
        .iter()
        .map(|(a, _)| a)
        .product()
}

fn part_two(s: &str) -> usize {
    let mut hash = CountedHashSet::default();
    for line in s.lines() {
        hash.insert(line.parse().unwrap());
    }
    hash.get_n_most_common(3, true)
        .iter()
        .map(|(a, _)| a)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Function to modify for input to test
    fn input() -> &'static str {
        // TODO input
        "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"
    }

    #[test]
    fn test_one() {
        let output = part_one(input());

        // TODO fill this out
        assert_eq!(output, 186276);
    }

    #[test]
    fn test_two() {
        let output = part_two(input());

        // TODO fill this out
        assert_eq!(output, 193050);
    }
}
