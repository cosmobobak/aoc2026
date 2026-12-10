#!/usr/bin/env -S cargo +nightly -Zscript -q

---
[package]
edition = "2024"
---

const DECODE: [u8; 256] = {
    let mut decode = [255; 256];
    decode[b'r' as usize] = 0;
    decode[b'o' as usize] = 1;
    decode[b'y' as usize] = 2;
    decode[b'g' as usize] = 3;
    decode[b'b' as usize] = 4;
    decode[b'v' as usize] = 5;
    decode
};

fn solve(program: &str) -> u64 {
    let mut program = program
        .as_bytes()
        .iter()
        .map(|c| DECODE[*c as usize])
        .collect::<Vec<_>>();
    program.sort_unstable_by_key(|x| std::cmp::Reverse(*x));
    let rs = program.iter().filter(|i| **i == 0).count();
    program.rotate_right(rs);
    let mut current = DECODE[b'r' as usize];
    let mut distance = 0;
    for &byte in program.iter() {
        let next = byte;
        distance += single_step_cost(current, next);
        current = next;
    }
    distance
}

fn single_step_cost(src: u8, dst: u8) -> u64 {
    let src = u64::from(src);
    let dst = u64::from(dst);
    if dst > src {
        dst - src
    } else {
        6 - (src - dst)
    }
}

fn main() {
    for program in std::io::stdin().lines() {
        println!("{}", solve(program.unwrap().trim()));
    }
}
