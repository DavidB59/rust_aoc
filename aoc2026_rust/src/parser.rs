use std::env;
use std::fs;
// use std::str::FromStr;
#[derive(Debug, Eq, Hash, PartialEq, PartialOrd, Clone)]
pub enum Item {
    Num(u32),
    Text(String),
}
pub fn parse(filename: &str) -> Vec<Item> {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let file_path = format!("{manifest_dir}/src/input/{filename}");
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let result = contents
        .lines()
        .map(|line| match line.parse::<u32>() {
            Ok(n) => Item::Num(n),
            Err(_) => Item::Text(line.to_string()),
        })
        .collect();
    // dbg!(&result);
    result
}
