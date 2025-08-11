use string_transformer::Command;
use string_transformer::transformer::transformer;

fn main() {
    let output = transformer(vec![
        ("hello", Command::Uppercase),
        (" all roads lead to rome! ", Command::Trim),
        ("foo", Command::Append(1)),
        ("bar", Command::Append(5)),
    ]);

    println!("Transformer's results:\n{}", output.join("\n"))
}
