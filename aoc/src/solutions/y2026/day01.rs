use std::collections::BTreeMap;

use itertools::Itertools;

aoc_harness::aoc_main!(2026 day 1, both [solve] => (261880080, 80366627), example part1 EG => 186276, example part2 EG => 193050);

fn solve(input: &str) -> (u64,u64) {
    let ns = input.lines()
    .map(|x| x.parse::<u64>().unwrap());
    let mut map : BTreeMap<u64, usize> = BTreeMap::new();
    for n in ns {
        *map.entry(n).or_default() += 1;
    }
    let top : Vec<_> = map.iter().sorted_by(|a,b| b.1.cmp(a.1)).take(3).collect();
    let bottom : Vec<_> = map.iter().sorted_by(|a,b| a.1.cmp(b.1)).take(3).collect();
    let p1 = top.into_iter().map(|x| *x.0).product();
    let p2 = bottom.into_iter().map(|x| *x.0).product();
    (p1,p2)
}

const EG: &str = "57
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
76
";