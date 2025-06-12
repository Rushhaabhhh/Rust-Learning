//! Index-based **Arena Allocator** for graphs, ASTs, and cyclic structures.
//!
//! Idiomatic Rust Graph Insight:
//! Fighting `Rc<RefCell<Node>>` for graphs is slow and error-prone. Instead, store all
//! nodes contiguously in a single `Vec<Node<T>>` (cache-friendly!) and reference nodes
//! with copyable `NodeId` handles. Edges can form cycles without owning nodes. Dropping
//! the arena releases the stored values and their adjacency lists.

/// Index valid within the arena that created it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(usize);

#[derive(Debug)]
struct GraphNode<T> {
    value: T,
    neighbors: Vec<NodeId>,
}

#[derive(Debug, Default)]
pub struct GraphArena<T> {
    nodes: Vec<GraphNode<T>>,
}

impl<T> GraphArena<T> {
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    pub fn add_node(&mut self, value: T) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(GraphNode {
            value,
            neighbors: Vec::new(),
        });
        id
    }

    pub fn add_edge(&mut self, from: NodeId, to: NodeId) -> Result<(), &'static str> {
        if from.0 >= self.nodes.len() || to.0 >= self.nodes.len() {
            return Err("node id out of bounds");
        }
        self.nodes[from.0].neighbors.push(to);
        Ok(())
    }

    pub fn get(&self, id: NodeId) -> Option<&T> {
        self.nodes.get(id.0).map(|n| &n.value)
    }

    /// Breadth-first traversal supporting arbitrary cycles safely without `Rc`/`RefCell`.
    pub fn bfs_values(&self, start: NodeId) -> Vec<&T> {
        if start.0 >= self.nodes.len() {
            return Vec::new();
        }
        let mut visited = vec![false; self.nodes.len()];
        let mut queue = std::collections::VecDeque::new();
        let mut order = Vec::new();

        visited[start.0] = true;
        queue.push_back(start);

        while let Some(curr) = queue.pop_front() {
            let node = &self.nodes[curr.0];
            order.push(&node.value);
            for &next in &node.neighbors {
                if !visited[next.0] {
                    visited[next.0] = true;
                    queue.push_back(next);
                }
            }
        }
        order
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arena_handles_cyclic_graphs_cleanly_without_rc_refcell() {
        let mut g = GraphArena::new();
        let a = g.add_node("gateway");
        let b = g.add_node("orders");
        let c = g.add_node("inventory");

        g.add_edge(a, b).unwrap();
        g.add_edge(b, c).unwrap();
        g.add_edge(c, a).unwrap(); // cycle!

        assert_eq!(g.bfs_values(a), vec![&"gateway", &"orders", &"inventory"]);
        assert_eq!(g.get(b), Some(&"orders"));
    }
}
