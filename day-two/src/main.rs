//! Command line executable for running part one and part two
use std::time::Instant;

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

/// Structure representing the pathway
#[derive(Debug, Default)]
pub struct Waypoints {
    pointer: usize,
}
impl Waypoints {
    pub fn next_waypoint(&mut self, c: char) -> usize {
        let idx = Waypoints::waypoint_to_index(c);
        if idx <= self.pointer {
            // We need to cycle
            let dist_to_rollover = 6 - self.pointer;
            self.pointer = idx;
            return dist_to_rollover + idx;
        }
        let steps = idx - self.pointer;
        self.pointer = idx;
        steps
    }

    /// waypoint to index
    fn waypoint_to_index(c: char) -> usize {
        match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => {
                panic!("Not valid input")
            }
        }
    }
}

fn part_one(s: &str) -> usize {
    let mut waypoints = Waypoints::default();
    let mut steps = 0;
    for c in s.trim().chars() {
        steps += waypoints.next_waypoint(c);
    }
    steps
}

/// Enum for sorting
#[derive(Debug, PartialEq, PartialOrd, Ord, Eq)]
/// NOTE -- order is actually reversed, but that's alright because that's what we are hoping for
pub enum Roygbv {
    R = 0,
    O = 5,
    Y = 4,
    G = 3,
    B = 2,
    V = 1,
}
impl TryFrom<char> for Roygbv {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Roygbv::R),
            'o' => Ok(Roygbv::O),
            'y' => Ok(Roygbv::Y),
            'g' => Ok(Roygbv::G),
            'b' => Ok(Roygbv::B),
            'v' => Ok(Roygbv::V),
            _ => Err("Bad value"),
        }
    }
}
impl From<Roygbv> for char {
    fn from(value: Roygbv) -> Self {
        match value {
            Roygbv::R => 'r',
            Roygbv::O => 'o',
            Roygbv::Y => 'y',
            Roygbv::G => 'g',
            Roygbv::B => 'b',
            Roygbv::V => 'v',
        }
    }
}

fn part_two(s: &str) -> usize {
    // Sort steps by the most challenging expected
    let mut input: Vec<Roygbv> = s.trim().chars().map(|c| c.try_into().unwrap()).collect();
    input.sort();
    let input: String = input
        .into_iter()
        .map(<Roygbv as Into<char>>::into)
        .collect();
    part_one(&input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_one() {
        let output = part_one("obbvb");
        assert_eq!(output, 16);
        let output = part_one("roygbv");
        assert_eq!(output, 11);
        let output = part_one("vbgyor");
        assert_eq!(output, 30);
        let output = part_one("vvvvvv");
        assert_eq!(output, 35);
    }

    #[test]
    fn test_two() {
        let output = part_two("rybryb");
        assert_eq!(output, 32);
        let output = part_two("vrvbvg");
        assert_eq!(output, 33);
        let output = part_two("groovyyoyo");
        assert_eq!(output, 55);
        let output = part_two("roygbvroygbvroygbv");
        assert_eq!(output, 103);
    }
}
