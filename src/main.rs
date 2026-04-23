use std::env;

fn greeting(name: &str) -> String {
    if name.is_empty() {
        String::from("Hello, world!")
    } else {
        format!("Hello, {}! Welcome to Rust.", name)
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let name = if args.len() > 1 { &args[1] } else { "" };
    println!("{}", greeting(name));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_greeting() {
        assert_eq!(greeting(""), "Hello, world!");
    }

    #[test]
    fn test_personalized_greeting() {
        assert_eq!(greeting("Prakhar"), "Hello, Prakhar! Welcome to Rust.");
    }
}
