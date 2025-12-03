// Stack and Heap

fn main() {
    let x: i32 = 3;
    // x = 4;   //  Giving error because x is immutable.
    println!("{}", x);
    stack_fn();
    heap_fn();
    update_string();
}

fn stack_fn() {
    let a: i32 = 10;
    let b: i32 = 20;
    let c: i32 =  a + b;
    println!("The sum of a {} and b {} is {}", a, b, c);
}

fn heap_fn() {
    let s1: String = String::from("Hello");
    let s2: String = String::from("World");
    let combined: String = format!("{} {}", s1, s2);
    println!("The combined string is {}", combined);
}

fn update_string() {
    let mut s1: String =  String::from("Intial string");
    println!("Before update: {}", s1);
    println!("Capacity: {}, Length: {}, pointer: {:p}", s1.capacity(), s1.len(), s1.as_ptr());

    s1.push_str(" additional string");
    println!("Capacity: {}, length: {}, pointer: {:p}", s1.capacity(), s1.len(), s1.as_ptr());
    println!("Updated String: {}", s1);

}
 
