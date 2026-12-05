use std::{
    collections::HashSet,
    io::{read_to_string, stdin},
};

fn exec_op(num: i32, op: &str) -> i32 {
    if op.len() == 3 {
        let other: i32 = op[1..2].parse().unwrap();
        if num == 0 {
            return other;
        }
        let res: i32 = format!("{}{}", num, other).parse().unwrap();
        return res;
    }

    if &op[1..2] == "*" {
        let other: i32 = op[2..3].parse().unwrap();
        return num * other;
    }

    if &op[1..2] == "/" {
        let other: i32 = op[2..3].parse().unwrap();
        return num / other;
    }

    if op == "[oct]" {
        let res: i32 = format!("{:o}", num).parse().unwrap();
        return res;
    }

    if op == "[bksp]" {
        if num < 10 {
            return 0;
        }

        let num_s = num.to_string();
        let res: i32 = num_s[..num_s.len() - 1].parse().unwrap();
        return res;
    }

    let from = &op[1..2];
    let to = &op[4..5];
    let res: i32 = num.to_string().replace(from, to).parse().unwrap();
    return res;
}

fn solve1(num: i32, ops: &[&str], set: &mut HashSet<i32>, cnt: i32) {
    if cnt == 0 {
        set.insert(num);
        return;
    }

    for op in ops {
        let nxt_num = exec_op(num, op);
        solve1(nxt_num, ops, set, cnt - 1);
    }
}

fn solve2(num: i32, ops: &[&str], set: &mut HashSet<i32>) {
    set.insert(num);

    for op in ops {
        let nxt_num = exec_op(num, op);
        if nxt_num < 10000 && !set.contains(&nxt_num) {
            solve2(nxt_num, ops, set);
        }
    }
}

fn main() {
    let input = read_to_string(stdin()).unwrap();
    let ops: Vec<_> = input.split_whitespace().collect();

    let mut set1: HashSet<i32> = HashSet::new();
    solve1(0, &ops, &mut set1, 3);
    let res1: i32 = set1.iter().sum();
    println!("{res1}");

    let mut set2: HashSet<i32> = HashSet::new();
    solve2(0, &ops, &mut set2);
    let res2: i32 = set2.iter().sum();
    println!("{res2}");
}
