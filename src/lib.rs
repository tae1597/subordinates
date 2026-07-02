// C:\Users\Tae\.gemini\antigravity\scratch\subordinates\src\lib.rs

/// Parses the next u32 from the raw byte slice.
/// Leverages fast direct matching on byte values to skip ASCII whitespace and read digits.
#[inline(always)]
pub fn parse_next_u32(raw_buffer: &[u8], byte_cursor: &mut usize) -> Option<u32> {
    while *byte_cursor < raw_buffer.len() && raw_buffer[*byte_cursor] <= b' ' {
        *byte_cursor += 1;
    }
    if *byte_cursor >= raw_buffer.len() {
        return None;
    }
    let mut val_lookup: u32 = 0;
    while *byte_cursor < raw_buffer.len() && raw_buffer[*byte_cursor] > b' ' {
        val_lookup = val_lookup * 10 + (raw_buffer[*byte_cursor] - b'0') as u32;
        *byte_cursor += 1;
    }
    Some(val_lookup)
}

/// Algorithm A: Iterative DFS with a manual stack and flat Forward Star adjacency list representation.
/// This avoids recursion stack overflow and avoids nested vector allocations.
pub fn solve_iterative_dfs(n: usize, parent_lookup: &[u32]) -> Vec<u32> {
    if n == 0 {
        return Vec::new();
    }
    
    // Step 1: Count children for each node to construct prefix-sum offsets.
    let mut child_counts = vec![0u32; n + 1];
    for offset_idx in 2..=n {
        let parent_node = parent_lookup[offset_idx] as usize;
        child_counts[parent_node] += 1;
    }

    // Step 2: Compute child offsets (prefix sums) for the flat edge buffer.
    // child_offsets[u] points to the start of children of node u in flat_edges_buffer.
    let mut child_offsets = vec![0u32; n + 2];
    for offset_idx in 1..=n {
        child_offsets[offset_idx + 1] = child_offsets[offset_idx] + child_counts[offset_idx];
    }

    // Step 3: Populate the flat edges buffer.
    let mut flat_edges_buffer = vec![0u32; n - 1];
    let mut edge_cursors = child_offsets.clone();
    for offset_idx in 2..=n {
        let parent_node = parent_lookup[offset_idx] as usize;
        let insertion_idx = edge_cursors[parent_node] as usize;
        flat_edges_buffer[insertion_idx] = offset_idx as u32;
        edge_cursors[parent_node] += 1;
    }

    // Step 4: Run the iterative DFS using a manual stack.
    let mut subordinates_count = vec![0u32; n + 1];
    let mut dfs_stack_buffer = Vec::with_capacity(n);

    // Push the root node (1) along with its start edge cursor.
    dfs_stack_buffer.push((1u32, child_offsets[1] as usize));

    while let Some((node, child_idx)) = dfs_stack_buffer.pop() {
        let child_end = child_offsets[node as usize + 1] as usize;
        if child_idx < child_end {
            // Re-push parent with the next child index for when we backtrack.
            dfs_stack_buffer.push((node, child_idx + 1));
            
            // Push child node to visit next.
            let child_node = flat_edges_buffer[child_idx];
            dfs_stack_buffer.push((child_node, child_offsets[child_node as usize] as usize));
        } else {
            // Post-order processing: All children have been fully processed.
            // Propagate subtree size to the parent node.
            if node > 1 {
                let parent_node = parent_lookup[node as usize] as usize;
                subordinates_count[parent_node] += subordinates_count[node as usize] + 1;
            }
        }
    }

    subordinates_count
}

/// Algorithm B: Leaf-to-root queue-based propagation (topological order reduction).
/// Leverages the in-degrees (number of children) to push nodes from leaves to root,
/// completely avoiding the need to construct adjacency lists.
pub fn solve_leaf_to_root(n: usize, parent_lookup: &[u32]) -> Vec<u32> {
    if n == 0 {
        return Vec::new();
    }

    // Step 1: Compute child count (in-degree) for each parent.
    let mut child_counts = vec![0u32; n + 1];
    for offset_idx in 2..=n {
        let parent_node = parent_lookup[offset_idx] as usize;
        child_counts[parent_node] += 1;
    }

    // Step 2: Initialize queue buffer with all leaf nodes (child_count == 0).
    let mut leaf_queue_buffer = Vec::with_capacity(n);
    for offset_idx in 1..=n {
        if child_counts[offset_idx] == 0 {
            leaf_queue_buffer.push(offset_idx as u32);
        }
    }

    let mut subordinates_count = vec![0u32; n + 1];
    let mut queue_cursor: usize = 0;

    // Step 3: Iteratively pull from queue, propagate counts, and decrement parent's child counts.
    while queue_cursor < leaf_queue_buffer.len() {
        let current_node = leaf_queue_buffer[queue_cursor] as usize;
        queue_cursor += 1;

        if current_node != 1 {
            let parent_node = parent_lookup[current_node] as usize;
            
            // Add subtree size (subordinates of current_node + 1 for current_node itself)
            subordinates_count[parent_node] += subordinates_count[current_node] + 1;
            
            // Decrement remaining child counts of the parent
            child_counts[parent_node] -= 1;
            if child_counts[parent_node] == 0 {
                leaf_queue_buffer.push(parent_node as u32);
            }
        }
    }

    subordinates_count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_case() {
        let n = 5;
        // Parents of node 2, 3, 4, 5 (1-based index mapping: parent[2]=1, parent[3]=1, parent[4]=2, parent[5]=2)
        let parent_lookup = vec![0, 0, 1, 1, 2, 2];
        
        let result_dfs = solve_iterative_dfs(n, &parent_lookup);
        let result_topo = solve_leaf_to_root(n, &parent_lookup);
        
        assert_eq!(&result_dfs[1..=n], &[4, 2, 0, 0, 0]);
        assert_eq!(&result_topo[1..=n], &[4, 2, 0, 0, 0]);
    }

    #[test]
    fn test_single_node() {
        let n = 1;
        let parent_lookup = vec![0, 0];
        let result_dfs = solve_iterative_dfs(n, &parent_lookup);
        let result_topo = solve_leaf_to_root(n, &parent_lookup);
        assert_eq!(&result_dfs[1..=n], &[0]);
        assert_eq!(&result_topo[1..=n], &[0]);
    }

    #[test]
    fn test_linear_chain() {
        let n = 5;
        // 1 -> 2 -> 3 -> 4 -> 5
        let parent_lookup = vec![0, 0, 1, 2, 3, 4];
        let result_dfs = solve_iterative_dfs(n, &parent_lookup);
        let result_topo = solve_leaf_to_root(n, &parent_lookup);
        assert_eq!(&result_dfs[1..=n], &[4, 3, 2, 1, 0]);
        assert_eq!(&result_topo[1..=n], &[4, 3, 2, 1, 0]);
    }

    #[test]
    fn test_star_graph() {
        let n = 5;
        // 1 -> 2, 3, 4, 5
        let parent_lookup = vec![0, 0, 1, 1, 1, 1];
        let result_dfs = solve_iterative_dfs(n, &parent_lookup);
        let result_topo = solve_leaf_to_root(n, &parent_lookup);
        assert_eq!(&result_dfs[1..=n], &[4, 0, 0, 0, 0]);
        assert_eq!(&result_topo[1..=n], &[4, 0, 0, 0, 0]);
    }
}
