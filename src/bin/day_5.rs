use std::collections::HashSet;

use aoc26::utils::*;
use regex::Regex;

fn append(result: u64, val:u64) -> u64 {
    if result != 0 { result * 10 + val } else { val }
}

fn replace(result: &str, from: char, to: char) -> u64 {
    let r: String =result.replace(from, &to.to_string());
    r.parse::<u64>().unwrap()
}

fn oct(result: u64) -> u64 {
    let mut n: u64 = result;
    let mut nums: Vec<u64> = Vec::new();
    let mut oct: u64 = 0;
    
    while n / 8 > 0 {
        nums.push(n%8);
        n/=8;
    }
    nums.push(n);

    for i in 0..nums.len() {
        oct+=nums[i]*10_u64.pow(i as u32);
    }
    oct
}

fn main () {
    let file: String = "inputs/day_5.txt".to_string();
    let buttons: String = txt_to_vector_lines(file)[0].clone();
    let buttons_vec:Vec<&str> = buttons.split_whitespace().collect();
    
    let rgx_rules: Vec<Regex> = vec![
        Regex::new(r"^\[\d\]$").unwrap(),
        Regex::new(r"^\[\*\d\]$").unwrap(),
        Regex::new(r"^\[/\d\]$").unwrap(),
        Regex::new(r"^\[\d\->\d\]$").unwrap(),
        Regex::new(r"^\[oct\]$").unwrap(),
        Regex::new(r"^\[bksp\]$").unwrap()
    ];

    let mut combinations: Vec<Vec<u8>> = Vec::new();
    println!("Fase de creación de las combinaciones");
    for t in 1..=3 {
        for i in 0..buttons_vec.len().pow(t as u32) {
            let mut div: usize = i;
            let mut vec_pos: Vec<usize> = Vec::new();
            while div / buttons_vec.len() > 0 {
                vec_pos.push(div%buttons_vec.len());
                div/=buttons_vec.len();
            }
            vec_pos.push(div);
            let mut aux: Vec<u8> = Vec::new();
            for j in 0..t {
                if j < vec_pos.len(){
                    aux.push(vec_pos[j] as u8);
                }
                else {
                    aux.push(0 as u8);
                }
            }
            //aux.reverse();
            combinations.push(aux);
        }
    }

    println!("Fase de creación del hash");
    let mut diff_numbers: HashSet<u64> = HashSet::new();
    for list_instr in combinations.iter() {
        let mut result: u64 = 0;
        for instr in list_instr {
 
            let instr_str: &str = buttons_vec[*instr as usize];
            let mut i: usize = 0;
            let mut founded_type = false;

            while i < rgx_rules.len() && !founded_type {
                founded_type = rgx_rules[i].is_match(instr_str);
                if !founded_type {
                    i+=1
                }
            }

            match i {
                0 => result = append(result, instr_str.chars().nth(1).unwrap().to_digit(10).unwrap()as u64),
                1 => result = result * instr_str.chars().nth(2).unwrap().to_digit(10).unwrap() as u64,
                2 => result = result / instr_str.chars().nth(2).unwrap().to_digit(10).unwrap() as u64,
                3 => result = replace(&result.to_string(), instr_str.chars().nth(1).unwrap(), instr_str.chars().nth(4).unwrap()),
                4 => result = oct(result),
                5 => result /= 10,
                _ => panic!("Err")
            }

        }
        diff_numbers.insert(result); 
    }

    println!("Fase de suma del hash");
    let mut sum: u128 = 0;
    for element in diff_numbers.iter() {
        sum+=*element as u128;

    }
    println!("Task 1: {sum}");

}