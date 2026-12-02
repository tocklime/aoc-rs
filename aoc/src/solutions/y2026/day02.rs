use std::cmp::Ordering;

use itertools::Itertools;

aoc_harness::aoc_main!(2026 day 2, part1 [p1] => 3505, part2 [p2] => 5869,
    example part1 "obbvb" => 16,
    example part1 "roygbv" => 11,
    example part1 "vbgyor" => 30,
    example part1 "vvvvvv" => 35,
    example part2 "rybryb" => 32,
    example part2 "vrvbvg" => 33,
    example part2 "groovyyoyo" => 55,
    example part2 "roybrvroygbvroygbv" => 103,
);

fn as_int(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unknown colour: {c}"),
    }
}

fn step_to(pos: usize, target: usize) -> usize {
    pos + match target.cmp(&(pos % 6)) {
        Ordering::Less | Ordering::Equal => 6 + target - (pos % 6),
        Ordering::Greater => target - (pos % 6),
    }
}

fn p1(input: &str) -> usize {
    input.trim().chars().map(as_int).fold(0, step_to)
}
fn p2(input: &str) -> usize {
    input
        .trim()
        .chars()
        .map(as_int)
        .sorted_by_key(|&x| if x == 0 { x } else { 6 - x })
        .fold(0, step_to)
}
