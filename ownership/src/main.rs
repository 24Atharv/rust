// fn main() {
//     let x = 1;
//     let y = 3;
//     println!("{}", sum(x,y));
//     println!("Hello, world");
// }

// fn sum(a: i32, b: i32) -> i32 {
//     let c: i32 = a + b;
//     return c
// }


// Scope variable
// fn main() {
//     let x = 1;
//     // {   // y is a Scope vaiables
//     //     let y = 3;
//     //     println!("{}", y);
//     // }
//     // println!("{}", x);
//     let x1 = x;
// }


// Heap Variables
// fn main() {
//     let s1: String = String::from("Hello");
//     let s2 = s1;
//     let s3 = s2;  // s3 is the new owner.
//     println!("{}", s3);
// }

// fn main() {
//     let my_string: i32 = 2;
//     takes_ownership(some_string: my_string);
// }

// fn takes_ownership(some_string: i32) {
//     println!("{}", some_string);
// }


// fn main() {
//     let my_string: String = String::from("Hello");
//     // takes_ownership(some_string: my_string.clone());

// }

// fn takes_ownership(some_string: String) {
//     println!("{}", some_string);
// }

// Backing to the original one 
// fn main() {
//     let my_string: String = String::from("Hello");
//     let my_string_3 = takes_ownership(some_string: my_string);
//     println!("{}", my_string_3);
// }

// fn takes_ownership(some_string: String) -> String {
//     println!("{}", some_string);
//     return some_string;
// }


fn main() {
    let s1 = String::from("hello");
    let s2 = takes_ownership(s1);
    println!("{}", s2);
}

fn takes_ownership(some_string: String) -> String {
    println!("{}", some_string);
    return some_string;
}
