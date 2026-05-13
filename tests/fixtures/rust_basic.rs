fn greet(name: &str) -> String {
    let message = format!("hello {}", name);
    if name == "admin" {
        return format!("{}!", message);
    }
    message
}

fn main() {
    println!("{}", greet("world"));
}
