/*
Día 4
________________________
Tiempo tarea 1:
TIempo tarea 2:
*/
use std::{collections::HashSet, hash::Hash, os::windows::io::IntoRawHandle};
use aoc26::utils::*;

fn is_illegible(v:&Vec<char>) -> bool {
    let mut illegible = false;
    let mut i: usize = 0;
    while i < v.len() && !illegible {
        illegible = "?".chars().next().unwrap() == v[i];
        i+=1;
    }   
    illegible
}

fn diff_c_types(v:&Vec<char>) -> HashSet<char> {
    let mut c_types: HashSet<char> = HashSet::new();
    c_types.insert("?".chars().next().unwrap());
    
    for c in v {
        c_types.insert(*c);
    }

    c_types
}

fn count_instructions(line:&Vec<char>) -> u32 {
    let mut reflected: bool = true;
    let mut legible_instr: u32 = 0;
    let mut chunk_size: usize = 1;
    let mut i: usize;
    let mut j: usize;

    while chunk_size < line.len() {
        //println!("{}", chunk_size);
        i=1;
        while i < line.len() / chunk_size && reflected {
            j=0;
            while j < chunk_size && reflected {
                reflected = line[0+j] == line[i*chunk_size+j];
                //println!("Reflejado: {}, ChunkSize: {}, nChunk: {}, Chunk0_j: {}, ChunkIt_j: {}", reflected, chunk_size, i, line[0+j], line[i+j]);
                j+=1
            }
            i+=1
        }
        if reflected && line.len() % chunk_size != 0 {
            let offset: usize = line.len() % chunk_size;
            let i0: usize = line.len()-offset;
            let mut k: usize = 0;
            //println!("_____________________________________________________________"); 
            while reflected && k < offset {
                reflected = line[0+k] == line[i0+k];
                //println!("Reflejado: {}, ChunkSize: {}, Offset: {}, StartPosLastChunk: {}, Chunk0_j: {}, ChunkIt_j: {}", reflected, chunk_size, offset, i0, line[0+k], line[i0+k]);
                k+=1
            }
            //println!("_____________________________________________________________"); 
        }
        if !reflected {
            reflected = true;
        }
        else {
            legible_instr += chunk_size as u32;
            break;
        }
        chunk_size+=1;
    }


    if legible_instr > 0 {legible_instr} else {line.len() as u32}
}

fn count_numbers_of_questions_marks(line:&Vec<char>) -> u32 {
    let mut question_marks:u32 = 0;
    for c in line {
        question_marks += if *c == '?' {1} else {0}
    }
    question_marks
}

fn main() {
    let file: String = "inputs/day_4.txt".to_string();
    let lines: Vec<String> = txt_to_vector_lines(file);
    let v_chars: Vec<Vec<char>> = vec_string_to_matrix_char(lines);
    //let v_chars: Vec<Vec<char>> = vec_string_to_matrix_char(vec!["o??v???y".to_string()]);
    let mut n_instructions: u32 = 0;

    for line in 0..v_chars.len() {
        if is_illegible(&v_chars[line]) {
            let h_line_chars: HashSet<char> = diff_c_types(&v_chars[line]);
            if h_line_chars.len() <= 2 {
                n_instructions+=1;
            }
            else {
                let mut all_instructions: Vec<u32> = Vec::new();
                let instructions: Vec<char> = vec!['r','o','y','g','b','v'];
                let n: usize = count_numbers_of_questions_marks(&v_chars[line]) as usize;
                let mut comb: Vec<char> = Vec::new();
                
                for i in 0..n {
                    comb.push(instructions[0]);
                }

                for i in 0..instructions.len().pow(n as u32) {
                    for j in 0..comb.len() {
                        comb[j] = instructions[0];
                    }

                    let mut div: usize = i;
                    let mut vec_pos: Vec<usize> = Vec::new();
                    while div / instructions.len() > 0 {
                        vec_pos.push(div%instructions.len());
                        div/=instructions.len();
                    }
                    vec_pos.push(div);

                    for k in 0..vec_pos.len() {
                        comb[k] = instructions[vec_pos[k]];
                    }
                    let mut cleaned_line: Vec<char> = v_chars[line].clone();
                    let mut question_marks: usize = 0;

                    for t in 0..cleaned_line.len() {
                        if cleaned_line[t] == '?' {
                            cleaned_line[t] = comb[question_marks];
                            question_marks+=1;
                        }
                    }
                    all_instructions.push(count_instructions(&cleaned_line))
                }
                let mut min: u32 = v_chars[line].len() as u32;

                for number in all_instructions.iter() {
                    if *number < min {
                        min = *number
                    }
                }
                n_instructions+=min;
            }
        }
        else {
            n_instructions += count_instructions(&v_chars[line]);
        }
    }
    println!("{n_instructions}")
}

