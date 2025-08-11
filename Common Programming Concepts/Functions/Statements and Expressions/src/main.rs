fn main() {
    let x = 5;

    let y = {
        let mut x = 3;
        x += 1;
        x
    };

    println!("The value of y is: {}", y);
}
