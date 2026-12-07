/*
    Día 3
    ________________________
    Tiempo tarea 1:
    TIempo tarea 2:
*/

use aoc26::utils::*;

pub struct Vec2 {
    x: usize,
    y: usize
}

impl Vec2 {
    pub fn new(y:usize, x:usize) -> Self {
        Self { x, y }
    }
}

impl PartialEq for Vec2 {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

pub struct Square {
    tl: Vec2,
    tr: Vec2,
    bl: Vec2,
    br: Vec2
}

impl Square {
    pub fn new(tl: Vec2, tr: Vec2, bl: Vec2, br:Vec2) -> Self {
        Self { tl: tl, tr: tr, bl: bl, br: br }
    }
}

impl PartialEq for Square {
    fn eq(&self, other: &Self) -> bool {
        self.tl == other.tl && self.tr == other.tr && self.bl == other.br && self.bl == other.br
    }
}

fn square_in(square: &Square, vec: &Vec<Square>) -> bool {
    let mut found: bool = false;
    let mut i: usize = 0;
    
    while i < vec.len() && !found {
        found = square == &vec[i];
        i+=1
    }
    found
} 

fn main() {
    let file: String = "inputs/day_3.txt".to_string();
    let lines: Vec<String> = txt_to_vector_lines(file);
    // let lines: Vec<String> = vec![
    //     String::from("#####"),
    //     String::from("#####"),
    //     String::from("#####"),
    //     String::from("#####"),
    //     String::from("#####"),
    // ];
    let mut squares: Vec<Square> = Vec::new();
    let mut matrix_char: Vec<Vec<char>> = Vec::new();

    for l in lines.iter(){
        matrix_char.push(l.chars().collect());
    }

    for size_square in (1..matrix_char.len()).rev() {
        //println!("{size_square}");
        for i in 0..(matrix_char.len() - size_square) {
            for j in 0..(matrix_char[i].len() - size_square) {
                let tree: char = "#".chars().next().unwrap();

                if matrix_char[i][j] == tree && matrix_char[i+size_square][j] == tree 
                && matrix_char[i][j+size_square] == tree && matrix_char[i+size_square][j+size_square] == tree {
                    let tl: Vec2 = Vec2::new(i,j);
                    let tr: Vec2 = Vec2::new(i,j+size_square);
                    let bl: Vec2 = Vec2::new(i+size_square,j);
                    let br: Vec2 = Vec2::new(i+size_square,j+size_square);
                    let sqr: Square = Square::new(tl,tr,bl,br);
                    if !square_in(&sqr, &squares) {
                        squares.push(sqr);
                    }
                }
            }
        }
    }
    let lenght= squares.len();
    println!("{lenght}");

    // for size_square in 1..(matrix_char.len()/2 as usize) {
        
    // }
}