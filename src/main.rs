mod systems;

fn main() {
    if let Ok(result) = systems::calc::eval_string("(2 + 4) * 4 ^ 2") {
        println!("{result}");
    }
}
