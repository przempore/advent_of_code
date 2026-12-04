use clap::Parser;
use std::collections::HashMap;
use std::fmt::Write;
use std::fs;

fn hello() -> String {
    "hello, world!".to_string()
}

#[derive(Parser, Debug)]
struct Cli {
    #[arg(short, long)]
    path: std::path::PathBuf,
}

fn main() {
    let args = Cli::parse();
    let input = fs::read_to_string(&args.path).expect("could not read file");

    let parsed = parse(&input);
    let result_first = solution1(&parsed);
    println!("Solution1: {result_first}");
    let result_second = solution2(&parsed);
    println!("Solution2: {result_second}");
}

fn parse(input: &String) -> Vec<u32> {
    input
        .lines()
        .map(|line| line.trim().parse::<u32>().expect("malformed number"))
        .collect()
}

fn print_conuted(counted: &HashMap<u32, u32>) {
    print!("Counted: {{");
    for (c, n) in counted {
        print!("{c}: {n}, ");
    }
    println!("}}")
}

fn sort(counted: HashMap<u32, u32>) -> Vec<u32> {
    let mut sorted: Vec<(u32, u32)> = counted.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));
    sorted.iter().map(|(a, _)| *a).collect()
}

fn solution1(data: &Vec<u32>) -> u32 {
    let counted = count(&data);
    let sorted = sort(counted);
    count_3_most_frequent(&sorted)
}

fn count(data: &Vec<u32>) -> HashMap<u32, u32> {
    let mut counted = HashMap::new();
    for n in data {
        counted
            .entry(*n)
            .and_modify(|e| *e += 1 as u32)
            .or_insert(1 as u32);
    }
    counted
}

fn solution2(data: &Vec<u32>) -> u32 {
    let counted = count(&data);
    let sorted = sort(counted);
    count_3_least_frequent(&sorted)
}

fn count_3_most_frequent(data: &Vec<u32>) -> u32 {
    let top3: Vec<u32> = data.iter().take(3).map(|c| *c).collect();
    for a in &top3 {
        println!("{a}");
    }

    top3.iter().fold(1, |acc, &x| acc * x)
}

fn count_3_least_frequent(data: &Vec<u32>) -> u32 {
    let top3: Vec<u32> = data.iter().rev().take(3).map(|c| *c).collect();
    for a in &top3 {
        println!("{a}");
    }

    top3.iter().fold(1, |acc, &x| acc * x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple() {
        assert_eq!(hello(), "hello, world!");
    }

    #[test]
    fn example1() {
        let data = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        assert_eq!(186276, solution1(data));
    }

    #[test]
    fn example2() {
        let data = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        assert_eq!(193050, solution2(data));
    }
}
