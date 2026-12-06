fn valid_arrangement(pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    use std::collections::{HashMap, VecDeque};

    fn f(node: i32, graph: &mut HashMap<i32, VecDeque<i32>>, acc: &mut Vec<Vec<i32>>) {
        while let Some(prev) = graph.get_mut(&node).unwrap().pop_front() {
            f(prev, graph, acc);
            acc.push(vec![prev, node]);
        }
    }

    let mut graph = HashMap::new();
    let mut in_outs = HashMap::new();

    for p in &pairs {
        graph.entry(p[1]).or_insert(VecDeque::new()).push_back(p[0]);
        graph.entry(p[0]).or_insert(VecDeque::new());
        *in_outs.entry(p[1]).or_insert(0) += 1;
        *in_outs.entry(p[0]).or_insert(0) -= 1;
    }

    let mut start = -1;
    for (node, count) in &in_outs {
        if *count == 1 {
            start = *node;
            break;
        }
    }

    if start == -1 {
        start = pairs[0][0];
    }

    let mut ret = vec![];
    f(start, &mut graph, &mut ret);
    ret
}

fn main() {
    let pairs = vec![vec![5, 1], vec![4, 5], vec![11, 9], vec![9, 4]];
    let ret = valid_arrangement(pairs);
    println!("ret={ret:?}");
}
