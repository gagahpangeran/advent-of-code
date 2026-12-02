use std::{
    collections::HashMap,
    io::{read_to_string, stdin},
};

const PATTERN: &str = "roygbv";
const N: i32 = PATTERN.len() as i32;

fn solve(arr: &[i32]) -> i32 {
    let mut res = 0;
    for i in 0..arr.len() {
        let cur = arr[i];
        let prev = if i == 0 { 0 } else { arr[i - 1] };
        let diff = cur - prev;
        res += if diff <= 0 { diff + N } else { diff };
    }
    res
}

fn main() {
    let mut idx = HashMap::new();
    for (i, ch) in PATTERN.char_indices() {
        idx.insert(ch, i as i32);
    }

    let input = read_to_string(stdin()).unwrap();
    let mut arr: Vec<i32> = input
        .chars()
        .map(|c| {
            let val = idx[&c];
            if val == 0 { N } else { val }
        })
        .collect();

    let res1 = solve(&arr);
    println!("{res1}");

    arr.sort_by(|a, b| b.cmp(a));
    let res2 = solve(&arr);
    println!("{res2}");
}
