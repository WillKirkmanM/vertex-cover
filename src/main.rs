use std::collections::{HashMap, HashSet};

/// Finds an approximate vertex cover using a fast, greedy 2-approximation algorithm.
///
/// This algorithm iterates through the edges and adds both endpoints to the
/// cover if the edge isn't already covered.
///
/// - `edges`: A slice of tuples, where each tuple (u, v) represents an edge.
///
/// Returns a HashSet containing the vertices in the approximate cover.
pub fn approx_vertex_cover(edges: &[(usize, usize)]) -> HashSet<usize> {
    let mut cover = HashSet::new();
    let mut is_edge_covered = vec![false; edges.len()];

    // Iterate over every edge
    for (i, &(u, v)) in edges.iter().enumerate() {
        // If this edge is not already covered by a vertex we've picked...
        if !is_edge_covered[i] {
            // ...then we add *both* its vertices to the cover.
            cover.insert(u);
            cover.insert(v);

            // Now, mark all edges (including this one) that are
            // connected to u or v as "covered".
            for (j, &(n1, n2)) in edges.iter().enumerate() {
                if !is_edge_covered[j] {
                    if n1 == u || n1 == v || n2 == u || n2 == v {
                        is_edge_covered[j] = true;
                    }
                }
            }
        }
    }
    cover
}

/// Builds an adjacency list representation of the graph.
/// This is easier to work with when removing vertices.
fn build_graph(edges: &[(usize, usize)]) -> HashMap<usize, HashSet<usize>> {
    let mut adj: HashMap<usize, HashSet<usize>> = HashMap::new();
    for &(u, v) in edges {
        adj.entry(u).or_default().insert(v);
        adj.entry(v).or_default().insert(u);
    }
    adj
}

/// Helper to "remove" a vertex and its incident edges.
/// It returns a new, smaller graph.
fn remove_vertex(
    graph: &HashMap<usize, HashSet<usize>>,
    vertex: usize,
) -> HashMap<usize, HashSet<usize>> {
    let mut new_graph = graph.clone();

    // Remove the vertex itself and get its neighbors
    if let Some(neighbors) = new_graph.remove(&vertex) {
        // Go through all its neighbors and remove the edge pointing back
        for &neighbor in &neighbors {
            if let Some(neighbor_adj) = new_graph.get_mut(&neighbor) {
                neighbor_adj.remove(&vertex);
            }
        }
    }
    new_graph
}

/// The core recursive function to find the *minimum* vertex cover.
fn min_vertex_cover_recursive(
    graph: &HashMap<usize, HashSet<usize>>,
) -> HashSet<usize> {
    // Base case: If the graph has no edges, the cover is empty.
    if graph.values().all(|neighbors| neighbors.is_empty()) {
        return HashSet::new();
    }

    // Find any edge (u, v) to branch on.
    // We just find the first vertex 'u' that has neighbors.
    let (&u, neighbors) = graph
        .iter()
        .find(|(_v, neighbors)| !neighbors.is_empty())
        .unwrap(); // Safe to unwrap because we checked the base case.
    
    // Get its first neighbor 'v'
    let &v = neighbors.iter().next().unwrap();

    // Case 1: Include vertex 'u' in the cover
    // Remove 'u' and all its incident edges
    let graph_without_u = remove_vertex(graph, u);
    let mut cover_with_u = min_vertex_cover_recursive(&graph_without_u);
    cover_with_u.insert(u);

    // Case 2: Include vertex 'v' in the cover
    // Remove 'v' and all its incident edges
    let graph_without_v = remove_vertex(graph, v);
    let mut cover_with_v = min_vertex_cover_recursive(&graph_without_v);
    cover_with_v.insert(v);

    // Return the smaller of the two covers
    if cover_with_u.len() < cover_with_v.len() {
        cover_with_u
    } else {
        cover_with_v
    }
}

/// Public wrapper function for the minimum cover algorithm.
///
/// - `edges`: A slice of tuples, where each tuple (u, v) represents an edge.
///
/// Returns a HashSet containing the vertices in the *minimum* vertex cover.
/// **Warning:** This is NP-hard and very slow for large graphs.
pub fn min_vertex_cover(edges: &[(usize, usize)]) -> HashSet<usize> {
    let graph = build_graph(edges);
    min_vertex_cover_recursive(&graph)
}

fn main() {
    // Let's create a small graph:
    // A square (0-1-2-3) with one diagonal (0-2)
    //
    //   0 ----- 1
    //   | \     |
    //   |   \   |
    //   3 ----- 2
    //
    let edges = vec![(0, 1), (1, 2), (2, 3), (3, 0), (0, 2)];

    // 1. Run the fast approximate algorithm
    let approx_cover = approx_vertex_cover(&edges);
    println!("Approximate Cover: {:?}", approx_cover);
    println!("Approximate Cover Size: {}", approx_cover.len());

    println!("---");

    // 2. Run the slow exact algorithm
    let min_cover = min_vertex_cover(&edges);
    println!("Minimum (Exact) Cover: {:?}", min_cover);
    println!("Minimum Cover Size: {}", min_cover.len());
}

/*
Example Output:

Approximate Cover: {0, 1, 2, 3}
Approximate Cover Size: 4
---
Minimum (Exact) Cover: {0, 2}
Minimum Cover Size: 2

*/