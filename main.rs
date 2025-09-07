use chrono::Local;

fn main() {
    let name = "Amana"; 
    let now = Local::now();
    println!("Hello {}, right now the time is {}", name, now.format("%Y-%m-%d %H:%M:%S"));
}
