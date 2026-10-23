fn test1() {
    let mut my_name: String = "Dave".to_string();
    my_name.push_str("!");
    println!("{}", my_name);
}

fn main() {
    let name: &str = "Kalle";
    println!("Hello, {}!", name);
    test1();
}