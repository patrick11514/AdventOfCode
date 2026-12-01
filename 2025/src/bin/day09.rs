use core::panic;
use std::ops::RangeInclusive;

use advent_of_code_2025::{grid::Grid, load_file};

fn main() {
    let text = load_file("input.txt");
    let points = text
        .clone()
        .lines()
        .into_iter()
        .map(|l| {
            l.split(',')
                .map(|s| s.parse::<i64>().unwrap())
                .collect::<Vec<_>>()
        })
        .map(|vec| Point {
            x: vec[0],
            y: vec[1],
        })
        .collect::<Vec<_>>();

    let mut max = 0;

    for x in 0..points.len() {
        for y in (x + 1)..points.len() {
            let area = get_area(&points[x], &points[y]);
            if area > max {
                max = area;
            }
        }
    }

    println!("Star 1: {max}");

    //STAR 2

    let mut sides = Vec::new();

    for (p1, p2) in points.iter().zip(points.iter().cycle().skip(1)) {
        sides.push(if p1.x == p2.x {
            Side {
                orientation: Orientation::Y,
                static_side: p1.x,
                range: make_range(p1.y, p2.y),
            }
        } else {
            Side {
                orientation: Orientation::X,
                static_side: p1.y,
                range: make_range(p1.x, p2.x),
            }
        })
    }

    let mut max = 0;

    for x in 0..points.len() {
        for y in (x + 1)..points.len() {
            let p1 = &points[x];
            let p2 = &points[y];

            if !test_points(p1, p2, &sides) {
                continue;
            }

            let area = get_area(p1, p2);
            if area > max {
                max = area;
            }
        }
    }

    println!("Star 2: {max}");
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
struct Point {
    x: i64,
    y: i64,
}

fn get_area(p1: &Point, p2: &Point) -> i64 {
    ((p1.x - p2.x).abs() + 1) * ((p1.y - p2.y).abs() + 1)
}

fn make_range(fst: i64, snd: i64) -> std::ops::RangeInclusive<i64> {
    if fst > snd { snd..=fst } else { fst..=snd }
}

#[derive(PartialEq)]
enum Orientation {
    X,
    Y,
}

struct Side {
    static_side: i64,
    orientation: Orientation,
    range: RangeInclusive<i64>,
}

fn test_points(p1: &Point, p2: &Point, sides: &Vec<Side>) -> bool {
    //p1......
    //.      .
    //.......p2
    let rect_sides = vec![
        //p1......
        Side {
            orientation: Orientation::X,
            static_side: p1.y,
            range: p1.x..=p2.x,
        },
        //......p2
        Side {
            orientation: Orientation::X,
            static_side: p2.y,
            range: p1.x..=p2.x,
        },
        //p1
        //.
        //.
        Side {
            orientation: Orientation::Y,
            static_side: p1.x,
            range: p1.y..=p2.y,
        },
        //.
        //.
        //p2
        Side {
            orientation: Orientation::Y,
            static_side: p2.x,
            range: p1.y..=p2.y,
        },
    ];

    for side in rect_sides.into_iter() {
        let filtered = sides
            .iter()
            .filter(|s| s.orientation == side.orientation && s.static_side == side.static_side)
            .collect::<Vec<_>>();

        if filtered.len() == 0 {
            return false;
        }

        for s in filtered.into_iter() {
            for i in side.range.clone().into_iter() {
                if !s.range.contains(&i) {
                    return false;
                }
            }
        }
    }

    return true;
}
