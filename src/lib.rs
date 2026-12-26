use std;

pub struct Node {
    pub data: f32,
    pub left: Option<Box<Node>>,
    pub right: Option<Box<Node>>,
}

impl Node {
    // constructor
    pub fn new(data: f32) -> Self {
        Self {
            data: data,
            left: None,
            right: None,
        }
    }

    pub fn connect(&mut self, node: Node) {
        match self.data.total_cmp(&node.data) {
            std::cmp::Ordering::Greater => match &mut self.left {
                None => self.left = Some(Box::new(node)),
                Some(left) => left.connect(node),
            },

            std::cmp::Ordering::Less | std::cmp::Ordering::Equal => match &mut self.right {
                None => self.right = Some(Box::new(node)),
                Some(right) => right.connect(node),
            },
        }
    }

    pub fn in_order_collect(&self, out: &mut Vec<f32>) {
        // collect left node
        if let Some(left_node) = &self.left {
            left_node.in_order_collect(out);
        }

        // collect value of node
        out.push(self.data);

        //collect right node
        if let Some(right_node) = &self.right {
            right_node.in_order_collect(out);
        }
    }
}

pub struct BinaryTree {
    root: Option<Box<Node>>,
}

impl BinaryTree {
    // constructor
    pub fn new() -> Self {
        Self { root: None }
    }

    pub fn insert(&mut self, value: f32) {
        match &mut self.root {
            Some(root_node) => root_node.connect(Node::new(value)),
            None => self.root = Some(Box::new(Node::new(value))),
        }
    }

    pub fn to_vector(&self) -> Vec<f32> {
        let mut result = Vec::new();
        if let Some(root_node) = &self.root {
            root_node.in_order_collect(&mut result);
        }
        result
    }
}
