use utils::{cartesian::Point, grid2d::Grid2d};

aoc_harness::aoc_main!(2026 day 3, part1 [p1] => 277, part2 [p2] => 1103,
    example part1 EGS[0] => 1,
    example part1 EGS[1] => 1,
    example part1 EGS[2] => 1,
    example part1 EGS[3] => 1,
    example part1 EGS[4] => 2,
    example part1 EGS[5] => 2,
    example part1 EGS[6] => 2,
    example part1 EGS[7] => 2,
    example part1 EGS[8] => 5,
    example part1 EGS[9] => 30,
    example part2 EGS2[0] => 1,
    example part2 EGS2[1] => 1,
    example part2 EGS2[2] => 1,
    example part2 EGS2[3] => 1,
    example part2 EGS2[4] => 6,
    example part2 EGS2[5] => 6,
    example part2 EGS2[6] => 5,
    example part2 EGS2[7] => 196,
);

fn p1(input: &str) -> usize {
    let g = Grid2d::from_str(input, |x| x == '#');
    let mut c = 0;
    for (top_left, t) in g.indexed_iter() {
        if *t {
            //find top_right.
            for top_right in top_left
                .steps_to(Point::new(g.dim().x, top_left.y), false)
                .skip(1)
            {
                if g[top_right] {
                    let width = top_right.x - top_left.x;
                    // let _ = dbg!(top_left, top_right, width);
                    let bottom_left = Point::new(top_left.x, top_left.y + width);
                    if Some(&true) == g.get(bottom_left) {
                        let bottom_right = Point::new(top_right.x, bottom_left.y);
                        if g[bottom_right] {
                            c += 1;
                        }
                    }
                }
            }
        }
    }
    c
}

fn p2(input: &str) -> usize {
    let g = Grid2d::from_str(input, |x| x == '#');
    let mut c = 0;
    for (top_left, t) in g.indexed_iter() {
        if *t {
            //find top_right.
            // need to check every tree strictly right and loosely down of here.
            for top_right_y in top_left.y..g.dim().y {
                for top_right_x in top_left.x + 1..g.dim().x {
                    let top_right = Point::new(top_right_x, top_right_y);
                    if g[top_right] {
                        let delta_x = top_right.x - top_left.x;
                        let delta_y = top_right.y - top_left.y;
                        if let Some(bl_x) = top_left.x.checked_sub(delta_y)
                            && let Some(bl_y) = top_left.y.checked_add(delta_x)
                        {
                            let bottom_left = Point::new(bl_x, bl_y);
                            if Some(&true) == g.get(bottom_left) {
                                let bottom_right = Point::new(bottom_left.x + delta_x, bottom_left.y + delta_y);
                                if Some(&true) == g.get(bottom_right) {
                                    c += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    c
}

const EGS: [&str; 10] = [
    "#...#
.....
.....
.....
#...#
",
    ".#..#
.....
.....
.#..#
.....
",
    ".....
.....
.##..
.##..
.....
",
    "#.###
.##.#
##.##
.#.#.
.##.#
",
    "#..#
.##.
.##.
#..#
",
    "#...#
.....
..#.#
.....
#.#.#
",
    "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
    ".##..
.##.#
.....
#.##.
..##.
",
    "#.#.#
.....
#.#.#
.....
#.#.#
",
    "#####
#####
#####
#####
#####
",
];

const EGS2: [&str; 8] = [
    "#...#
.....
.....
.....
#...#
",
    ".#...
....#
.....
#....
...#.
",
    "..#..
.....
#...#
.....
..#..
",
    "....#..
.......
#......
.......
......#
.......
..#....
",
    "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
    "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
    "#.###
.##.#
##.##
.#.#.
.##.#
",
    "#######
#######
#######
#######
#######
#######
#######
",
];
