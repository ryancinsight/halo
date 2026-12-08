#[cfg(test)]
mod tests {
    use halo::alloc::buddy::{BuddyAllocator, HEAP_SIZE, MAX_ORDER};
    use core::alloc::Layout;
    use core::ptr::NonNull;

    #[test]
    fn test_buddy_alloc_basic() {
        let mut allocator = BuddyAllocator::new(HEAP_SIZE).expect("Failed to create allocator");
        // Alloc and dealloc one small block
        let layout = Layout::from_size_align(64, 64).unwrap();
        let ptr = allocator.alloc(layout).unwrap();

        // This crashes:
        unsafe {
             allocator.dealloc(ptr, layout);
        }
    }

    #[test]
    fn test_buddy_alloc_coalesces_on_dealloc() {
        let mut allocator = BuddyAllocator::new(HEAP_SIZE).expect("Failed to create allocator");
        let small = Layout::from_size_align(64, 64).unwrap();
        let ptr = allocator.alloc(small).unwrap();
        unsafe {
            allocator.dealloc(ptr, small);
        }

        // Deallocating must merge the block back up the tree; otherwise the
        // full-heap allocation below cannot be satisfied.
        let full = Layout::from_size_align(HEAP_SIZE, 4096).unwrap();
        assert!(
            allocator.alloc(full).is_some(),
            "the freed block must coalesce back into the full heap"
        );
    }

    #[test]
    fn test_tree_indexing() {
        // Test basic tree logic
        let mut allocator = BuddyAllocator::new(HEAP_SIZE).expect("Failed to create allocator");
    }
}
