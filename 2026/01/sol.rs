use std::{
    collections::HashMap,
    io::{read_to_string, stdin},
};

fn main() {
    let input = read_to_string(stdin()).unwrap();

    let arr: Vec<i32> = input
        .split_whitespace()
        .map(|f| f.parse::<i32>().unwrap())
        .collect();

    let cnt = arr.iter().fold(HashMap::new(), |mut map, num| {
        *map.entry(num).or_insert(0) += 1;
        map
    });

    let mut pairs: Vec<_> = cnt.iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(a.1));

    let res1 = pairs.iter().take(3).fold(1, |acc, x| acc * *x.0);

    pairs.sort_by(|a, b| a.1.cmp(b.1));

    let res2 = pairs.iter().take(3).fold(1, |acc, x| acc * *x.0);

    println!("{res1}\n{res2}");
}
