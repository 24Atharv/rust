// fn main() {
//     println!("Hello, world!");
// }

// Numbers, Variables Declarations
// fn main() {
//     let x: i8 = 1;
//     let y: u8 = 6; // the unsigned no. need to be positive.
//     let z: f32 = 5421.32;


//     println!("x: {}, y: {}, z: {}", x, y, z);
// }


// Boolean
// fn main() {
//     let is_male: bool = true;
//     let is_above_18: bool = true;

//     if is_male {
//         println!("You are a male");
//     } else {
//         println!("You are not a male");
//     } 
//     if is_male && is_above_18 {
//         println!("You are legal male");
//     }
// }


// String
fn main() {
    let greeting: String = String::from("Hello");
    let greet: &str = "Hello World";
    println!("{}", greeting);
    println!("{}", greet);
    // println!("{}", greeting.chars().nth(1000))
}

