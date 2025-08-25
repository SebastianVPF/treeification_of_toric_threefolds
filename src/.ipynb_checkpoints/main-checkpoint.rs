use std::fs::read_to_string;
use num_bigint::BigUint;
use num_bigint::ToBigUint;
use std::str::FromStr;
use std::thread;
use std::sync::{Arc, Mutex};
use std::fs::File;
use std::io::{self, Write};

fn main() {
    let file_name = "/Users/sebastianvanderploegfallon/rust_things/yinan_big_example_as_tree/one_face_tree_data.txt";
    let num_new_face_leaves_to_num_combos: Vec<BigUint> = read_list_of_big_ints_from_file(file_name);

    //two face trees    
    let two_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&num_new_face_leaves_to_num_combos, &num_new_face_leaves_to_num_combos);
    write_biguints_to_file_text("two_face_tree_data.txt", &two_face_tree_leaves_to_num_combos).unwrap();

    //four face trees
    let four_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&two_face_tree_leaves_to_num_combos, &two_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("four_face_tree_data.txt", &four_face_tree_leaves_to_num_combos).unwrap();

    //eight face trees
    let eight_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&four_face_tree_leaves_to_num_combos, &four_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("eight_face_tree_data.txt", &eight_face_tree_leaves_to_num_combos).unwrap();

    //sixteen face trees
    let sixteen_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&eight_face_tree_leaves_to_num_combos, &eight_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("sixteen_face_tree_data.txt", &sixteen_face_tree_leaves_to_num_combos).unwrap();

    //32 face trees
    let thirty_two_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&sixteen_face_tree_leaves_to_num_combos, &sixteen_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("thirty_two_face_tree_data.txt", &thirty_two_face_tree_leaves_to_num_combos).unwrap();

    //64 face trees
    let sixty_four_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&thirty_two_face_tree_leaves_to_num_combos, &thirty_two_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("sixty_four_face_tree_data.txt", &sixty_four_face_tree_leaves_to_num_combos).unwrap();

    //128 face trees
    let one_two_eight_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&sixty_four_face_tree_leaves_to_num_combos, &sixty_four_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("one_two_eight_face_tree_data.txt", &one_two_eight_face_tree_leaves_to_num_combos).unwrap();

    //256 face trees
    let two_five_six_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&one_two_eight_face_tree_leaves_to_num_combos, &one_two_eight_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("two_five_six_face_tree_data.txt", &two_five_six_face_tree_leaves_to_num_combos).unwrap();

    //512 face trees
    let five_one_two_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&two_five_six_face_tree_leaves_to_num_combos, &two_five_six_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("five_one_two_face_tree_data.txt", &five_one_two_face_tree_leaves_to_num_combos).unwrap();

    //1024 face trees
    let ten_twenty_four_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&five_one_two_face_tree_leaves_to_num_combos, &five_one_two_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("ten_twenty_four_face_tree_data.txt", &ten_twenty_four_face_tree_leaves_to_num_combos).unwrap();

    //2048 face trees
    let twenty_fourty_eight_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&ten_twenty_four_face_tree_leaves_to_num_combos, &ten_twenty_four_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("twenty_fourty_eight_face_tree_data.txt", &twenty_fourty_eight_face_tree_leaves_to_num_combos).unwrap();

    //4096 face trees
    let fourty_ninety_six_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&twenty_fourty_eight_face_tree_leaves_to_num_combos, &twenty_fourty_eight_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("fourty_ninety_six_face_tree_data.txt", &fourty_ninety_six_face_tree_leaves_to_num_combos).unwrap();

    //4608
    let fourty_six_oh_eight_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&fourty_ninety_six_face_tree_leaves_to_num_combos, &five_one_two_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("fourty_six_oh_eight_face_tree_data.txt", &fourty_six_oh_eight_face_tree_leaves_to_num_combos).unwrap();

    //4864
    let fourty_eight_sixty_four_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&fourty_six_oh_eight_face_tree_leaves_to_num_combos, &two_five_six_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("fourty_eight_sixty_four_face_tree_data.txt", &fourty_eight_sixty_four_face_tree_leaves_to_num_combos).unwrap();

    //4992
    let fourty_nine_ninety_two_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&fourty_eight_sixty_four_face_tree_leaves_to_num_combos, &one_two_eight_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("fourty_nine_ninety_two_face_tree_data.txt", &fourty_nine_ninety_two_face_tree_leaves_to_num_combos).unwrap();

    //5008
    let five_zero_zero_eight_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&fourty_nine_ninety_two_face_tree_leaves_to_num_combos, &sixteen_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("five_zero_zero_eight_face_tree_data.txt", &five_zero_zero_eight_face_tree_leaves_to_num_combos).unwrap();

    //5016
    let fifty_sixteen_face_tree_leaves_to_num_combos: Vec<BigUint> = combine_num_added_leaves(&five_zero_zero_eight_face_tree_leaves_to_num_combos, &eight_face_tree_leaves_to_num_combos);
    write_biguints_to_file_text("fifty_sixteen_face_tree_data.txt", &fifty_sixteen_face_tree_leaves_to_num_combos).unwrap();
    
}
//recall: 5016 = 8 * 3 * 11 * 19
//5016 = 2048 + 2048 + 512 + 256 + 128 + 16 + 8


fn write_biguints_to_file_text(filename: &str, data: &[BigUint]) -> io::Result<()> {
    //thanks to AI :(
    let mut file = File::create(filename)?;
    for biguint in data {
        writeln!(file, "{}", biguint)?; // Writes the string representation and a newline
    }
    Ok(())
}

fn combine_num_added_leaves(first_vec: &Vec<BigUint>, second_vec: &Vec<BigUint>) -> Vec<BigUint>{
    //instantiate the vector with the right size
    let first_len = first_vec.len();
    let second_len = second_vec.len();
    let mut combined_vec: Vec<BigUint> = Vec::with_capacity(first_len + second_len - 1); 
    //populate with temporary values
    for _x in 0..(first_len + second_len - 1){
        combined_vec.push(BigUint::ZERO);
    }

    //parallelization happens here
    //yielding a vector called data_from_threads
    let data_from_threads: Arc<Mutex<Vec<(usize, Vec<BigUint>)>>> = Arc::new(Mutex::new(Vec::new()));
    
    thread::scope(|s| {
        let mut handles = vec![];
    
        for i in 0..8 {
            let vec_clone = Arc::clone(&data_from_threads);
            let handle = s.spawn(move || {
                let mut vec_guard = vec_clone.lock().unwrap(); // Acquire lock
                //set up relevant indices
                let mut relevant_num_added_leaves: Vec<u64> = Vec::new();
                for y in 0..(first_len + second_len - 1){
                    if y % 8 == i{
                        relevant_num_added_leaves.push(y.try_into().unwrap());
                    }
                }
                vec_guard.push((i, combine_to_target_vec_of_num_added_leaves(first_vec, second_vec, &relevant_num_added_leaves))); // Push to vector
            });
            handles.push(handle);
        }
    
        for handle in handles {
            handle.join().unwrap();
        }
    });
    
    let mut actual_data_from_threads: Vec<(usize, Vec<BigUint>)> = Vec::new();
    for tup in data_from_threads.lock().unwrap().iter(){
        actual_data_from_threads.push(tup.clone());
    }

    for x in 0..actual_data_from_threads.len(){
        for y in 0..actual_data_from_threads[x].1.len(){
            combined_vec[8*y + actual_data_from_threads[x].0] = actual_data_from_threads[x].1[y].clone();
        }
    }

    //now we return the vector
    combined_vec
}

fn combine_to_target_vec_of_num_added_leaves(first_vec: &Vec<BigUint>, second_vec: &Vec<BigUint>, target_vec_num_added_leaves: &Vec<u64>) -> Vec<BigUint>{
    
    let mut vec_to_return: Vec<BigUint> = Vec::with_capacity(target_vec_num_added_leaves.len());
    for num_added_leaves in target_vec_num_added_leaves.iter(){
        vec_to_return.push(combine_to_target_num_added_leaves(first_vec, second_vec, *num_added_leaves));
    }
    vec_to_return
}

fn combine_to_target_num_added_leaves(first_vec: &Vec<BigUint>, second_vec: &Vec<BigUint>, target_num_added_leaves: u64) -> BigUint{
    
    let mut current_sum: BigUint = BigUint::ZERO;
    for x in 0..first_vec.len(){
        let x_as_uint: u64 = x.try_into().unwrap();
        let len_second_vec: u64 = second_vec.len().try_into().unwrap();
        if (target_num_added_leaves >= x_as_uint) && (target_num_added_leaves < (x_as_uint + len_second_vec)) {
            //we should be in good shape
            let first_big_uint: BigUint = first_vec[x].to_biguint().unwrap();
            let second_vec_idx: usize = target_num_added_leaves.try_into().unwrap();
            let second_big_uint: BigUint = second_vec[second_vec_idx - x].to_biguint().unwrap();
            let partial_sum: BigUint = first_big_uint * second_big_uint;
            current_sum += partial_sum;
        }
    }
    current_sum
}

fn read_list_of_big_ints_from_file(file_name: &str) -> Vec<BigUint>{
    let read_strings: Vec<String> = read_to_string(file_name)
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect();  // gather them together into a vector

    let mut read_ints: Vec<BigUint> = Vec::new();

    for int_str in read_strings.iter(){
        let bigint_from_str = BigUint::from_str(int_str).unwrap();
        read_ints.push(bigint_from_str);
    }
    
    read_ints
}