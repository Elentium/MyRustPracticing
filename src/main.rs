mod stack;

use stack::Stack;

fn main() {
    let mut my_stack: Stack<i32> = Stack::new();

    my_stack.push(13);
    let popped = my_stack.pop();

    if let Some(value) = popped {
        println!("{}", value);
    }

    my_stack.push(1111);
    my_stack.push(1234);
    my_stack.push(-999);
    let peeked = my_stack.peek().unwrap_or(&0);

    println!("{}", peeked);

    for item in &my_stack {
        println!("{}", item);
    }
}
