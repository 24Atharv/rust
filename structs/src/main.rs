// struct User {
//     active: bool,
//     username: String,
//     email: String,
//     sign_in_count: u64
// }

// struct User {
//     name: String,
//     age: u32,
//     active: bool
// }

// fn main() {
//     let user1 = User {
//         active: true,
//         name: String::from("Atharv"),
//         age: 18
//     };
//     println!("User1 username: {:?}", user1.name);
//     println!("User1 age: {:?}", user1.age);
// }

// Implementing Structs
struct Rect {
    width: u32,
    height: u32
}

impl Rect {
    fn area(&self) -> u32 {
        self.width * self.height
    }
    fn perimeter(&self) -> u32 {
        return 2 * (self.width * self.height)
    }
}

fn main() {
    let rect: Rect = Rect {
        width: 30,
        height: 20,
    };
    println!("Area of rectangle is {}", rect.area());
    println!("Perimeter is {}", rect.perimeter());
}

