struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>,
}


pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
}

impl<T: PartialEq> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList { head: None }
    }

    pub fn add(&mut self, value: T) {
        let mut curr = &mut self.head;
        while let Some(node) = curr {
            curr = &mut node.next;
        }
        *curr = Some(Box::new(Node { value, next: None }));
    }

    pub fn pop(&mut self) -> Option<T> {
        let node = self.head.take()?;
        self.head = node.next;
        Some(node.value)
    }


    pub fn values(&self) -> Vec<&T> {
        let mut out = Vec::new();
        let mut curr = &self.head;
        while let Some(node) = curr {
            out.push(&node.value);
            curr = &node.next;
        }
        out
    }

    pub fn len(&self) -> usize {
        self.values().len()
    }

    pub fn contains(&self, value: &T) -> bool {
        self.values().contains(&value)
    }

    pub fn remove(&mut self, value: &T) -> bool {
        let mut curr = &mut self.head;
        while curr.as_ref().is_some_and(|node| node.value != *value) {
            curr = &mut curr.as_mut().unwrap().next;
        }
        match curr.take() {
            Some(node) => {
                *curr = node.next;
                true
            }
            None => false,
        }
    }
}


impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        let mut curr = self.head.take();
        while let Some(mut node) = curr {
            curr = node.next.take();
        }
    }
}