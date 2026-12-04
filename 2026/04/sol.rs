use std::io::{read_to_string, stdin};

fn is_valid(s: &str, pat: &mut Vec<char>) -> bool {
    let n = s.len();
    let m = pat.len();

    let mut l = 0;
    while l < n {
        let r = n.min(l + m);
        let t: Vec<_> = s[l..r].chars().collect();
        l += m;

        for j in 0..t.len() {
            if pat[j] != t[j] {
                if pat[j] == '?' {
                    pat[j] = t[j];
                } else if t[j] != '?' {
                    return false;
                }
            }
        }
    }

    true
}

fn solve(s: &str) -> usize {
    let n = s.len();
    for m in 1..=n {
        let mut pat: Vec<_> = s[..m].chars().collect();
        if is_valid(s, &mut pat) {
            return m;
        }
    }
    n
}

fn main() {
    let input = read_to_string(stdin()).unwrap();

    let arr: Vec<_> = input.split_whitespace().collect();

    let res1 = arr.iter().fold(0, |acc, s| acc + solve(s));
    println!("{res1}");

    let ss = input.replace("\n", "");
    let res2 = solve(ss.as_str());
    println!("{res2}");
}
