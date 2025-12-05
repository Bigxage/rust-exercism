fn main() {
    let input = "Solana"; // This is a string slice (&str)
    let output = reverse(input);
    println!("{} backwards is {}", input, output);
}

// Write the reverse function below
// Hint: It takes a string slice (&str) and returns a String object
fn reverse(input: &str) -> String {
    input.chars().rev().collect()  // <--- No semicolon = Implicit Return
}