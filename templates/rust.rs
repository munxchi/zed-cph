
use std::io::{self, Read};

/*
* Problem: {{PROBLEM_NAME}}
* Platform: {{PLATFORM}}
* URL: {{URL}}
* Time Limit: {{TIME_LIMIT}} ms | Memory Limit: {{MEMORY_LIMIT}} MB
*/

fn solve() {

    //let n: usize = 0;

    //let mut a: Vec<i64> = Vec::new();

}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let t: usize = 1;
    t = iter.next().unwrap().parse().unwrap();

    for _ in 0..t {
        solve();
    }
}

/*
* Hey, I am using zed-cph!
* https://github.com/prtbws/zed-cph
*/
