fn greeting() -> &'static str {
    "Hello from harness-service!"
}

fn main() {
    println!("{}", greeting());
}

#[cfg(test)]
mod tests {
    #[test]
    fn greets() {
        assert!(!super::greeting().is_empty());
    }
}
