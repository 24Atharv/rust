// enum Direction {
//     North,
//     South,
//     East,
//     West
// }

// fn main() {
//     let my_direction = Direction::North;
//     let new_direction = my_direction;
//     move_around(new_direction);
// }

// fn move_around(direction: Direction) {
//     // implements logic to move character around.
// }

// Define an enum called Shape
enum Shape {
    Circle(f64), // Variant with associated data (radius)
    Square(f64), // Variant with associated data (side length)
    Rectangle(f64, f64), // Variant with associated data (width, height)
}

fn calculate_area(shape: Shape) -> f64 {
    // calculate the area of the shape
    return 0
}

fn main() {
    // Create instances of different shapes
    let circle = Shape::Circle(5.0);
    let square = Shape::Square(4.0);
    let rectangle = Shape::Rectangle(3.0, 5.0);
}

