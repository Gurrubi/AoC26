/*
    Día 1
    ________________________
    Tiempo tarea 1: 29m 57 seg
    TIempo tarea 2: 6m 02 seg
*/
use aoc26::utils::*;
fn main() {
    let path = "inputs/day_1.txt";
    let file_to_lines = txt_to_vector_lines(path.to_string());
    let mut max: u32 = 0;
    let mut frequencies: Vec<(u32,u32)> = Vec::new();
    let it = file_to_lines.iter();
    let it2 = file_to_lines.iter();

    for line in it {
        let to_number_line = line.parse::<u32>().unwrap();
        if max <  to_number_line {
            max = to_number_line;
        }
    }
    for i in 0..max+1{
        frequencies.push((0,i));
    }

    for line in it2 {
        let to_number_line = line.parse::<u32>().unwrap();
        frequencies[to_number_line as usize].0 +=1 ;
    }

    frequencies.sort_by(|a,b| b.0.cmp(&a.0));
    let t1: u32 = frequencies[0].1 * frequencies[1].1 * frequencies[2].1;

    frequencies.sort_by(|a,b| a.0.cmp(&b.0));
    let mut k =0;
    
    while frequencies[k].0 == 0 {
        k+=1;
    }
    println!("{k}");
    let t2: u32 = frequencies[k].1 * frequencies[k+1].1 * frequencies[k+2].1;
    
    println!("Tarea 1: {t1}");
    println!("Tarea 2: {t2}");
}