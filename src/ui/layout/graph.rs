//! Which tables reference which.

/// Add everything reachable from a table, each one after what it leads to.
fn visit(start: usize, next: &[Vec<usize>], seen: &mut [bool], finished: &mut Vec<usize>) {
    seen[start] = true;
    let mut path = vec![(start, next[start].iter())];
    while let Some((node, rest)) = path.last_mut() {
        match rest.next() {
            Some(&child) if seen[child] => {}
            Some(&child) => {
                seen[child] = true;
                path.push((child, next[child].iter()));
            }
            None => {
                finished.push(*node);
                path.pop();
            }
        }
    }
}

/// Rank each table one step right of everything it references; only the link closing a loop is ignored.
pub(super) fn rank(children: &[Vec<usize>]) -> Vec<usize> {
    let mut seen = vec![false; children.len()];
    let mut order = Vec::new();
    for node in 0..children.len() {
        if !seen[node] {
            visit(node, children, &mut seen, &mut order);
        }
    }
    order.reverse();
    let mut position = vec![0; children.len()];
    for (index, &node) in order.iter().enumerate() {
        position[node] = index;
    }
    let mut ranks = vec![0; children.len()];
    for &node in &order {
        for &child in &children[node] {
            if position[child] > position[node] {
                ranks[child] = ranks[child].max(ranks[node] + 1);
            }
        }
    }
    ranks
}

/// The tables that are linked to each other, directly or not.
pub(super) fn connected_groups(neighbours: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut seen = vec![false; neighbours.len()];
    let mut groups = Vec::new();
    for start in 0..neighbours.len() {
        if seen[start] {
            continue;
        }
        let mut group = Vec::new();
        visit(start, neighbours, &mut seen, &mut group);
        group.sort_unstable();
        groups.push(group);
    }
    groups
}
