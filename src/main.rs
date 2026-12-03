/*
 * Reference Rust Book.
 *
 * cargo fmt -> format the code recommended way ...
 * cargo fix -> it will fix error... --allow-dirty flag must pass.
 * cargo clippy
 */

fn main() {
    let r = 8.0;
    println!("the area of the circle is {}", std::f64::consts::PI * r * r);
}
