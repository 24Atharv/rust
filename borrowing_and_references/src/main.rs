// fn main() {
//     let s1 = String::from("hello");
//     let s2 = &s1;

//     println!("{}", s2);
//     println!("{}", s1); // This is valid, the first pointer wasn't invalidated
// }


// fn main() {
//     let my_string: String = String::from("Hello, Rust!");
//     let s2: &String = &my_string;   // This are the multiple refernces. Borrowing hi kehde. can have multiple borrowing. 
//     let s3: &String = &my_string;
//     let s4: &String = &my_string;
//     let s5: &String = &my_string;
//     borrow_variable(&my_string);  // Pass a reference to my_string.
//     println!("{}", my_string);
// }

// fn borrow_variable(some_string: &String) {
//     println!("{}", some_string);
// }


// Mutable references.
// fn main() {
//     let mut s1: String = String::from("Hello");
//     // s1.push_str(" World");
//     update_str(&mut s1);
//     println!("{}", s1);
// }

// fn update_str(s: &mut String) { // Borrows a string 
//     s.push_str(" World");
// }


// fn main() {
//     let mut s1: String = String::from("Hello");
//     update_str(&mut s1);
//     println!("{}", s1);
// }

// fn update_str(s: &mut String) {
//     s.push_str(" World");
// }


// You can have single mutable reference at a time.
// If there is a mutable reference, you can't have another immutable reference either.
// fn main() {
//     let mut s1: String = String::from("Hello");
//     let s2: &mut String = &mut s1;

//     let s3: &String = &s1;
//     println!("{}", s3);
//     // s2.push_str(" World");
// }

// fn update_world(word: &mut String) {
//     word.push_str(" World");
// }


// fn main() {
//     let mut s1 = String::from("Hello");
//     let s2 = &mut s1;
//     update_word(&mut s1);  //  cannot borrow `s1` as mutable more than once at a time second mutable borrow occurs here
//     println!("{}", s1);
//     println!("{}", s2);
// }

// fn update_word(word: &mut String) {
//     word.push_str(" World");
// }

// fn main() {
//     let mut s1 = String::from("Hello");
//     let s2 = &mut s1;
//     let s3 = &s1;
    
//     println!("{}", s1);
//     println!("{}", s2);
// }

// fn update_word(word: &mut String) {
//     word.push_str(" World");
// }


// Rules of borrowing: 1)There can me many immutable references at the same time
// fn main() {
//     let  s1 = String::from("Hello");
//     let s2 = &s1;
//     let s3 = &s1;
    
//     println!("{}", s1);
//     println!("{}", s2);
//     println!("{}", s3);
// }
// No errors

//2) There can be only one mutable reference  at a time
// fn main() {
//     let mut s1 = String::from("Hello");
//     let s2 = &mut s1;                 // 1️⃣ First mutable borrow
//     let s3 = update_word(&mut s1);    // 2️⃣ Second mutable borrow while `s2` is still alive
    
//     println!("{}", s1);
//     println!("{}", s2);
// }
// Errors

// If there is a mutable reference , you can’t have another immutable reference either.
fn main() {
    let mut s1 = String::from("Hello");
    let s2 = &mut s1;  // 1️⃣ mutable borrow
    let s3 = &s1;      // 2️⃣ immutable borrow at the same time ❌

    println!("{}", s1);
    println!("{}", s2);
}

//1) Any number of immutable (&T) references allowed at the same time.

// 2) Exactly one mutable (&mut T) reference allowed at a time.

// ❌3) You cannot mix immutable and mutable references to the same value at the same time.
// Why?
// If immutable and mutable borrows coexisted, the mutable one could change the data while the immutable one is reading it — leading to inconsistent reads (like a data race).

