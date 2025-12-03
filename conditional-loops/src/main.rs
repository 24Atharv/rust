// pub fn main() {
//     let x = 99;
//     let is_even = is_even(x);
//     if is_even {
//         println!("{} is even", x);
//     } else {
//         println!("{} is odd", x);
//     }
// }

// pub fn is_even(x: i32) -> bool {
//     return x % 2 == 0;
// }

// fn main() {
//     let x : i32 = 34;
//     if x % 2 == 0 {
//         println!("{} The number is even", x);
//     } else {
//         println!("{} The number is odd", x);
//     }
// }

// fn main() {
//     for i: i32 in 0..10 {
//         print!("{} ", i);
//     }
// }

fn main() {
    // arrays, maps, strings
    let sentence: String = String:: from ("my name is atharv");
    let first_word: String = get_first_word(sentence);
    println!("First word is: {}", first_word);
}

// fn get_first_word(sentence: String) -> String {
//     let mut ans: String = String::from("");
//     for c in sentence.chars() {
//         ans.push_str( c.to_string().as_str());
//         if(c == ' ') {
//             break;
//         }
//     }
//     return ans;
// }

fn get_first_word(sentence: String) -> String {
    let mut ans = String::new();
    for c in sentence.chars() {
        if c == ' ' {
            break;
        }
        ans.push(c);
    }
    ans
}


