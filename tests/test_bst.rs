use rust_binary_tree::{BinaryTree, Node};

// ---------- helpers ----------

fn tree_from(values: &[f32]) -> BinaryTree {
    let mut tree = BinaryTree::new();
    for &v in values {
        tree.insert(v);
    }
    tree
}

fn node_from(root: f32, rest: &[f32]) -> Node {
    let mut node = Node::new(root);
    for &v in rest {
        node.connect(Node::new(v));
    }
    node
}

fn collect(node: &Node) -> Vec<f32> {
    let mut out = Vec::new();
    node.in_order_collect(&mut out);
    out
}

/// Bit patterns let us compare NaN (never equal to itself)
/// and tell -0.0 apart from 0.0 (which `==` treats as equal).
fn bits(values: &[f32]) -> Vec<u32> {
    values.iter().map(|v| v.to_bits()).collect()
}

fn left(node: &Node) -> &Node {
    node.left.as_deref().expect("expected a left child")
}

fn right(node: &Node) -> &Node {
    node.right.as_deref().expect("expected a right child")
}

// ---------- Node ----------

#[test]
fn new_node_is_a_leaf() {
    let node = Node::new(5.0);
    assert_eq!(node.data, 5.0);
    assert!(node.left.is_none());
    assert!(node.right.is_none());
}

#[test]
fn smaller_goes_left_and_larger_goes_right() {
    let node = node_from(5.0, &[3.0, 8.0]);
    assert_eq!(left(&node).data, 3.0);
    assert_eq!(right(&node).data, 8.0);
}

#[test]
fn connect_recurses_to_the_correct_position() {
    let node = node_from(10.0, &[5.0, 15.0, 7.0, 12.0]);
    assert_eq!(right(left(&node)).data, 7.0);
    assert_eq!(left(right(&node)).data, 12.0);
}

#[test]
fn connect_keeps_the_subtree_of_the_attached_node() {
    let mut root = Node::new(10.0);
    root.connect(node_from(5.0, &[3.0, 7.0]));
    assert_eq!(collect(&root), vec![3.0, 5.0, 7.0, 10.0]);
}

#[test]
fn in_order_collect_appends_without_clearing() {
    let node = node_from(2.0, &[1.0, 3.0]);
    let mut out = vec![99.0];
    node.in_order_collect(&mut out);
    assert_eq!(out, vec![99.0, 1.0, 2.0, 3.0]);
}

// ---------- empty and single value ----------

#[test]
fn empty_tree_gives_empty_vector() {
    assert!(BinaryTree::new().to_vector().is_empty());
}

#[test]
fn single_value_tree() {
    assert_eq!(tree_from(&[42.0]).to_vector(), vec![42.0]);
}

// ---------- general ordering ----------

#[test]
fn values_come_out_sorted() {
    let tree = tree_from(&[50.0, 30.0, 70.0, 20.0, 40.0, 60.0, 80.0]);
    assert_eq!(
        tree.to_vector(),
        vec![20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0]
    );
}

#[test]
fn negative_and_fractional_values() {
    let tree = tree_from(&[0.5, -1.5, 2.25, -3.0, 0.25]);
    assert_eq!(tree.to_vector(), vec![-3.0, -1.5, 0.25, 0.5, 2.25]);
}

#[test]
fn to_vector_does_not_consume_and_insert_still_works() {
    let mut tree = tree_from(&[2.0, 1.0]);
    assert_eq!(tree.to_vector(), tree.to_vector());
    tree.insert(1.5);
    assert_eq!(tree.to_vector(), vec![1.0, 1.5, 2.0]);
}

// ---------- duplicates ----------

#[test]
fn duplicates_are_all_kept() {
    let tree = tree_from(&[5.0, 3.0, 5.0, 3.0, 5.0]);
    assert_eq!(tree.to_vector(), vec![3.0, 3.0, 5.0, 5.0, 5.0]);
}

#[test]
fn duplicate_goes_to_the_right() {
    let node = node_from(5.0, &[5.0]);
    assert!(node.left.is_none());
    assert_eq!(right(&node).data, 5.0);
}

// ---------- NaN, infinities, signed zero ----------

#[test]
fn infinities_sort_to_the_ends() {
    let tree = tree_from(&[0.0, f32::INFINITY, f32::MAX, f32::NEG_INFINITY, f32::MIN]);
    assert_eq!(
        tree.to_vector(),
        vec![f32::NEG_INFINITY, f32::MIN, 0.0, f32::MAX, f32::INFINITY]
    );
}

#[test]
fn negative_zero_sorts_before_positive_zero() {
    let tree = tree_from(&[0.0, -0.0]);
    assert_eq!(bits(&tree.to_vector()), bits(&[-0.0, 0.0]));
}

#[test]
fn nan_is_ordered_by_its_sign_bit() {
    // Built from bits because the sign of f32::NAN is not guaranteed.
    let pos_nan = f32::from_bits(0x7fc0_0000);
    let neg_nan = f32::from_bits(0xffc0_0000);

    let tree = tree_from(&[1.0, pos_nan, f32::INFINITY, neg_nan, f32::NEG_INFINITY]);

    assert_eq!(
        bits(&tree.to_vector()),
        bits(&[neg_nan, f32::NEG_INFINITY, 1.0, f32::INFINITY, pos_nan])
    );
}

#[test]
fn nan_at_the_root_does_not_break_ordering() {
    let pos_nan = f32::from_bits(0x7fc0_0000);
    let tree = tree_from(&[pos_nan, 2.0, 1.0, pos_nan]);
    assert_eq!(bits(&tree.to_vector()), bits(&[1.0, 2.0, pos_nan, pos_nan]));
}

// ---------- sorted input (skewed tree) ----------
// Kept at 1,000 values: the code is recursive, so a much deeper
// tree can overflow the test thread's stack.

#[test]
fn ascending_input_builds_a_right_chain() {
    let values: Vec<f32> = (0..1_000).map(|i| i as f32).collect();
    let node = node_from(values[0], &values[1..]);

    let mut current = Some(&node);
    let mut depth = 0;
    while let Some(n) = current {
        assert!(n.left.is_none());
        current = n.right.as_deref();
        depth += 1;
    }

    assert_eq!(depth, values.len());
    assert_eq!(collect(&node), values);
}

#[test]
fn descending_input_comes_out_ascending() {
    let descending: Vec<f32> = (0..1_000).rev().map(|i| i as f32).collect();
    let ascending: Vec<f32> = (0..1_000).map(|i| i as f32).collect();
    assert_eq!(tree_from(&descending).to_vector(), ascending);
}
