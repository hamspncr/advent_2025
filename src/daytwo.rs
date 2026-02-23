use std::cmp;
use std::collections::HashSet;
use std::fs;

#[derive(Debug)]
struct IdRange(u64, u64);

impl IdRange {
    fn find_n_repeating(&self, n: usize) -> Vec<u64> {
        let mut repeating = vec![];

        for i in self.0..=self.1 {
            let i_str = i.to_string();
            let digit_count = i_str.len();
            let correct_length = digit_count % n == 0;
            if !correct_length || n > digit_count {
                continue;
            }

            let temp = String::from(&i_str[0..digit_count / n].repeat(n));
            let repeats = temp == i_str;

            if repeats {
                repeating.push(i);
            }
        }
        repeating
    }
}

fn parse_input() -> (Vec<IdRange>, usize) {
    let mut ranges = vec![];

    let contents = fs::read_to_string("./inputs/day_two.txt").expect("day_two.txt missing");
    let unparsed_ranges: Vec<&str> = contents.trim().split(",").collect();

    let mut max = 0;
    for unparsed in unparsed_ranges {
        let full: Vec<&str> = unparsed.split("-").collect();
        let start: u64 = full[0].parse().expect("failed to parse start of range");
        let end: u64 = full[1].parse().expect("failed to parse end of range");
        let end_digit_count = end.to_string().len();
        max = cmp::max(max, end_digit_count);

        ranges.push(IdRange(start, end));
    }

    (ranges, max)
}

// i KNOW this aint fast at all but i really wanted a solution where you just find all n repeating
// numbers cuz it looked cleaner (it's slow cuz you end up checking each number from each range a
// more than once, also i didn't want a solve_part1() and solve_part2()-like solution)
pub fn sol() -> (u64, u64) {
    let (ranges, max) = parse_input();
    let mut invalid_ids: HashSet<u64> = HashSet::new();
    for range in ranges.iter() {
        invalid_ids.extend(range.find_n_repeating(2));
    }
    let part1 = invalid_ids.iter().sum();

    for i in 3..max {
        for range in ranges.iter() {
            invalid_ids.extend(range.find_n_repeating(i));
        }
    }
    let part2 = invalid_ids.iter().sum();

    (part1, part2)
}
