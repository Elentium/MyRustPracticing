type Link<T> = Option<Box<Node<T>>>;

pub struct Stack<T> {
    head: Link<T>,
}

struct Node<T> {
    value: T,
    next: Link<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Self { head: None }
    }

    pub fn push(&mut self, val: T) {
        let head = self.head.take();
        let node: Link<T> = Some(Box::new(Node {
            value: val,
            next: head,
        }));
        self.head = node;
    }

    pub fn pop(&mut self) -> Option<T> {
        let head = self.head.take();
        match head {
            Some(boxed_node) => {
                let next = boxed_node.next;
                self.head = next;

                Some(boxed_node.value)
            }
            None => None,
        }
    }

    pub fn peek(&self) -> Option<&T> {
        match self.head.as_ref() {
            Some(boxed_node) => Some(&boxed_node.value),

            None => None,
        }
    }
}

pub struct StackIterator<'a, T> {
    next: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for StackIterator<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        match self.next.take() {
            Some(node) => {
                self.next = node.next.as_deref();

                Some(&node.value)
            }

            None => None,
        }
    }
}

impl<'a, T> IntoIterator for &'a Stack<T> {
    type Item = &'a T;
    type IntoIter = StackIterator<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        StackIterator {
            next: self.head.as_deref(),
        }
    }
}
