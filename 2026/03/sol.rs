use std::{
    collections::HashSet,
    io::{read_to_string, stdin},
};

fn main() {
    let input = read_to_string(stdin()).unwrap();
    let grid: Vec<_> = input.split('\n').collect();

    let mut coors = HashSet::new();
    for (i, s) in grid.iter().enumerate() {
        for (j, c) in s.chars().enumerate() {
            if c == '#' {
                coors.insert((i as i32, j as i32));
            }
        }
    }

    let mut res1 = 0;
    let mut res2 = 0;
    for &(i1, j1) in coors.iter() {
        for &(i2, j2) in coors.iter() {
            if i1 < i2
                && j1 < j2
                && i2 - i1 == j2 - j1
                && coors.contains(&(i1, j2))
                && coors.contains(&(i2, j1))
            {
                res1 += 1;
            }

            if i1 < i2 && j1 <= j2 {
                let di = i2 - i1;
                let dj = j2 - j1;
                if coors.contains(&(i1 + dj, j1 - di)) && coors.contains(&(i2 + dj, j2 - di)) {
                    res2 += 1;
                }
            }
        }
    }
    println!("{res1}\n{res2}");
}
