/*
 * Reference Rust Book.
 *
 * cargo fmt -> format the code recommended way ...
 * cargo fix -> it will fix error... --allow-dirty flag must pass.
 * cargo clippy
 *
 * cargo new [project_name] -> Create a new rust project.
 * cargo build -> create a executable file in /target/debug/rust-poc.exe (also when clone the repository then cd and cargo build.)
 * cargo build --release -> to compile it with optimizations
 * cargo run -> its will build and run the executable file.
 */

fn main() {
    let r = 8.0;
    println!("the area of the circle is {}", std::f64::consts::PI * r * r);
}
