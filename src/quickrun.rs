fn print_char(a: &mut String) {
    let mut vec: Vec<char> = Vec::new();
    for c in a.chars() {
        vec.insert(0, c);
        println!("{}", c);
    }

    a.clear();
    println!("{}", a);
    for c in vec.iter() {
        a.push(*c);
    }
}

struct Entity {
    hp: usize,
    damage: usize,
    name: String,
    id: usize,
}

static mut counter: usize = 0;
impl Entity {
    fn new(hp: usize, damage: usize, name: Option<String>) -> Self {
        unsafe {
            let name = match name {
                Some(str) => str,
                None => "Entity".to_string(),
            };

            counter = counter + 1;

            Self {
                name: name,
                hp: hp,
                damage: damage,
                id: counter,
            }
        }
    }
}

pub fn run() {
    let mut str = "Hello, world!".to_string();

    print_char(&mut str);
    println!("{}", str);
}
