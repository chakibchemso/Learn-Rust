use std::fs::File;
use std::io::Read;

fn main() {
    let f = File::open("hello.txt");

    match f {
        Ok(mut file) => {
            println!("File opened successfully");
            let mut s = String::new();
            file.read_to_string(&mut s).expect("failed to read file");
            println!("{}", s);
            file
        },
        Err(error) => panic!("Problem opening the file: {:?}", error),
    };
}
