// fn main() {

//     let s1 = String::from("hello");

//     // let len = calculate_length(&s1);


//     // let s2 = s1.clone();


//     // let s3 = String::from("he55do");

//     // let len3 = cacl_length(&s3);


// //we moved the vALUE INTO S2    
//     // println!("{}", s2);


// // println!("s1 = {}, s2 = {}, s3 = {}", s1, s2,s3);

// //     println!("The length of '{}' is {}.", s1, len);

// // println!("s3 = {}, s2 = {}, s1 = {}", s3, s2,s1);

// //     println!("The length of '{}' is {}.", s3, len3);

//         let mut ss1 = String::from("hello");


//         change(&mut ss1);

//         println!("{}", ss1);
// }

// // fn calculate_length(s: &String) -> usize {
// //     s.len()
// // }


// // fn cacl_length(str:&String)-> usize {

// //     str.len()
// // }

// fn change(s: &mut String) {
//     s.push_str(", world!");
// }

fn main() {
    let s1 = String::from("Rust");
    let s2 = &s1;

    print_string(s2);
    println!("s1 = {}", s1); // error!
}

fn print_string(s: &str) {
    println!("{}", s);
}
