use std::{fs::File, io::{BufRead, BufReader, Error}};

pub fn txt_to_vector_lines(path: String) -> Vec<String> {
    let f: Result<File, Error> = File::open(path);
    let to_vec: Vec<String> = match f {
        Ok(f) => file_to_vector_lines(f),
        Err(err) => panic!("Error al abrir el fichero {err}")
    }; 
    to_vec
}

pub fn vec_string_to_matrix_char(v: Vec<String>) -> Vec<Vec<char>> {
    let mut matrix: Vec<Vec<char>> = Vec::new();
    for element in v.iter() {
        matrix.push(element.chars().collect());
    }
    matrix
}

fn file_to_vector_lines(f: File) -> Vec<String> {
    let buf: BufReader<File> = BufReader::new(f);
    let mut file_to_vec: Vec<String> = Vec::new();
    for line in buf.lines() {
        match line {
            Ok(l) => file_to_vec.push(l.replace("\n", "").replace("\r", "")),
            Err(err) => panic!("Error al leer una linea del archivo {err}")
        }
    }
    file_to_vec
}