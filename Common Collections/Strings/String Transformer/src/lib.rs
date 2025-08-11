pub enum Command {
    Uppercase,
    Trim,
    Append(usize),
}

pub mod transformer {
    use super::Command;

    // TODO: Complete the function signature!
    pub fn transformer(input: Vec<(&str, Command)>) -> Vec<String> {
        let mut output = vec![];
        for i in input {
            let mut s = i.0.to_string();
            match i.1 {
                Command::Uppercase => s = s.to_uppercase(),
                Command::Trim => s = s.trim().to_string(),
                Command::Append(n) => s = s + &"bar".repeat(n),
            }
            output.push(s);
        }
        output
    }
}