pub fn print_string_and_return_len(str: &String) -> usize {
    println!("{}", &str);
    str.len()
}

pub fn print_string_info(str: &str) {
    let mut lines: usize = 1;
    let mut chars: usize = 0;
    let mut spaces: usize = 0;
    for c in str.chars() {
        chars += 1;
        match c {
            '\n' => {
                lines += 1;
            }
            ' ' => {
                spaces += 1;
            }
            _ => (),
        }
    }

    println!("Lines: {lines},\nCharacters: {chars},\nSpaces: {spaces}");
}
