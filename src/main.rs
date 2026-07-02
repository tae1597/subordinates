// C:\Users\Tae\.gemini\antigravity\scratch\subordinates\src\main.rs

use std::io::{self, Read, Write, BufWriter};

/// Parses the next u32 from the raw byte slice.
/// Leverages fast direct matching on byte values to skip ASCII whitespace and read digits.
#[inline(always)]
fn parse_next_u32(raw_buffer: &[u8], byte_cursor: &mut usize) -> Option<u32> {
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

/// Algorithm B: Leaf-to-root queue-based propagation (topological order reduction).
/// Leverages the in-degrees (number of children) to push nodes from leaves to root,
/// completely avoiding the need to construct adjacency lists.
fn solve_leaf_to_root(n: usize, parent_lookup: &[u32]) -> Vec<u32> {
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

fn main() -> io::Result<()> {
    // Read the entire stdin content into a heap-allocated byte buffer.
    // This allows single-pass, sequential, non-blocking cache-friendly memory scans.
    let mut raw_buffer = Vec::new();
    io::stdin().read_to_end(&mut raw_buffer)?;
    
    let mut byte_cursor = 0;
    let n = match parse_next_u32(&raw_buffer, &mut byte_cursor) {
        Some(val) => val as usize,
        None => return Ok(()),
    };
    
    let mut parent_lookup = vec![0u32; n + 1];
    for offset_idx in 2..=n {
        if let Some(parent_val) = parse_next_u32(&raw_buffer, &mut byte_cursor) {
            parent_lookup[offset_idx] = parent_val;
        }
    }
    
    // Deploy Algorithm B (Leaf-to-Root topological reduction) as the primary execution engine.
    let subordinates_count = solve_leaf_to_root(n, &parent_lookup);
    
    let stdout = io::stdout();
    let mut writer_buffer = BufWriter::new(stdout.lock());
    for offset_idx in 1..=n {
        write!(writer_buffer, "{}", subordinates_count[offset_idx])?;
        if offset_idx < n {
            write!(writer_buffer, " ")?;
        }
    }
    writeln!(writer_buffer)?;
    
    Ok(())
}
