/*
    Día 2
    ________________________
    Tiempo tarea 1: 47m 13 seg
    TIempo tarea 2:
*/
use aoc26::utils::*;

fn move_throught(instrucctions:&Vec<String>, flag:bool) -> u32 {
    let mut moved: u32 = 0;
    let waypoints  = ["r","o","y","g","b","v"];
    for line in instrucctions.iter() {
        for c in line.chars() {
            let mut curr_waypoint:u32 = moved % waypoints.len() as u32;
            
            if c == waypoints[curr_waypoint as usize].chars().next().unwrap() {
                curr_waypoint += 1;
                curr_waypoint = curr_waypoint % waypoints.len() as u32;
                moved+=1;
            }

            while c != waypoints[curr_waypoint as usize].chars().next().unwrap() {
                curr_waypoint += 1;
                curr_waypoint = curr_waypoint % waypoints.len() as u32;
                moved+=1;
            }
            let curr_c =waypoints[curr_waypoint as usize];
            if flag{
                println!("Para el istr {c} me moví {moved}, y estoy en {curr_c}");
            }
        }
    }
    moved
}

fn main() {
    let file: String = "inputs/day_2.txt".to_string();
    
    //let waypoints = ["v","b","g","y","o","r"];
    let instrucctions = txt_to_vector_lines(file);
    //let instrucctions: Vec<String> = ["r".to_string(),"o".to_string(),"y".to_string(),"g".to_string(),"b".to_string(),"v".to_string()].to_vec();
    let order_list_prior = ["r","v","b","g","y","o"];

    let moved: u32 = move_throught(&instrucctions, false);

    let mut first_l: Vec<char> = instrucctions[0].chars().collect();
    let mut last_ordered= 0;

    for k in 0..order_list_prior.len() {
        let order_c = order_list_prior[k].chars().next().unwrap();

        for i in last_ordered..first_l.len()-1 {
            if order_c != first_l[i] {
                for j in i+1..first_l.len() {
                    if order_c == first_l[j] {
                        let aux = first_l[i];
                        first_l[i] = first_l[j];
                        first_l[j] = aux;
                        last_ordered = i+1;
                    }
                }
            }
        }
    }
    let arrenged_instr : Vec<String> = vec![first_l.into_iter().collect()];
    let moved_2: u32 = move_throught(&arrenged_instr, true);
    println!("{}", arrenged_instr[0]);
    println!("Task 1: {moved}");
    println!("Task 2: {moved_2}");

}