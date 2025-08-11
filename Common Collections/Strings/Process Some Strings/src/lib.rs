pub fn trim_me(input: &str) -> String {
    input.trim().into()
}

pub fn compose_me(input: &str) -> String {
    input.to_string() + " world!"
}

pub fn replace_me(input: &str) -> String {
    input.to_string().replace("cars", "balloons")
}