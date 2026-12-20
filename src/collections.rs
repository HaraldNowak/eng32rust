//! Engine-specific collection types for the Eng32 translation.
//! This replaces the C++ template-based `GList<T>`.

use std::fmt::Debug;

/// A wrapper around `Vec<T>` that mimics the engine's `GList<T>` behavior.
/// In Rust, ownership is managed by the type system, so the 'iOwnsElements'
/// and 'pElemDeinit' logic from C++ is handled automatically by `Vec`'s drop implementation.
#[derive(Debug, Clone)]
pub struct GList<T> {
    elements: Vec<T>,
}

impl<T> GList<T> {
    /// Creates a new, empty `GList`.
    pub fn new() -> Self {
        Self { elements: Vec::new() }
    }

    /// Creates a new `GList` with a specific initial capacity.
    /// Mimics the `GList(int _iNumber, ...)` constructor.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            elements: Vec::with_capacity(capacity),
        }
    }

    /// Adds an element to the list.
    /// Mimics `int Add(T *pElement)`.
    pub fn add(&mut self, element: T) -> usize {
        self.elements.push(element);
        self.elements.len()
    }

    /// Returns the number of elements in the list.
    /// Mimics `int GetNumber()`.
    pub fn get_number(&self) -> usize {
        self.elements.len()
    }

    /// Returns a reference to the element at the specified index.
    /// Mimics `T *operator[](int index)`.
    pub fn get(&self, index: usize) -> Option<&T> {
        self.elements.get(index)
    }

    /// Returns a mutable reference to the element at the specified index.
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        self.elements.get_mut(index)
    }

    /// Clears the list.
    /// Mimics `void Flush()`.
    pub fn flush(&mut self) {
        self.elements.clear();
    }

    /// Returns the underlying vector for iteration.
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.elements.iter()
    }

    /// Returns the underlying vector for mutable iteration.
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.elements.iter_mut()
    }
}

// Implementation of meaningful trait conversions/implementations

impl<T> Default for GList<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_new() {
        let list: GList<i32> = GList::new();
        assert_eq!(list.get_number(), 0);
    }

    #[test]
    fn test_list_add() {
        let mut list = GList::new();
        list.add(10);
        list.add(20);
        assert_eq!(list.get_number(), 2);
        assert_eq!(list.get(0), Some(&10));
        assert_eq!(list.get(1), Some(&20));
    }

    #[test]
    fn test_list_get_mut() {
        let mut list = GList::new();
        list.add(10);
        if let Some(val) = list.get_mut(0) {
            *val = 15;
        }
        assert_eq!(list.get(0), Some(&15));
    }

    #[test]
    fn test_list_flush() {
        let mut list = GList::new();
        list.add(10);
        list.flush();
        assert_eq!(list.get_number(), 0);
    }

    #[test]
    fn test_list_with_capacity() {
        let list: GList<i32> = GList::with_capacity(10);
        assert_eq!(list.get_number(), 0);
    }

    #[test]
    fn test_list_out_of_bounds() {
        let mut list = GList::new();
        list.add(10);
        assert_eq!(list.get(1), None);
        assert_eq!(list.get_mut(1), None);
    }

    #[test]
    fn test_list_iteration() {
        let mut list = GList::new();
        list.add(1);
        list.add(2);
        list.add(3);
        let sum: i32 = list.iter().sum();
        assert_eq!(sum, 6);
    }

    #[test]
    fn test_list_mut_iteration() {
        let mut list = GList::new();
        list.add(1);
        list.add(2);
        for val in list.iter_mut() {
            *val *= 2;
        }
        assert_eq!(list.get(0), Some(&2));
        assert_eq!(list.get(1), Some(&4));
    }

    #[test]
    fn test_list_empty_iter() {
        let list: GList<i32> = GList::new();
        assert_eq!(list.iter().count(), 0);
    }

    #[test]
    fn test_list_default() {
        let list: GList<i32> = Default::default();
        assert_eq!(list.get_number(), 0);
    }

    #[test]
    fn test_list_clone() {
        let mut list = GList::new();
        list.add(1);
        list.add(2);
        let cloned = list.clone();
        assert_eq!(cloned.get_number(), 2);
        assert_eq!(cloned.get(0), Some(&1));
    }

    #[test]
    fn test_list_large_scale() {
        let mut list = GList::new();
        for i in 0..1000 {
            list.add(i);
        }
        assert_eq!(list.get_number(), 1000);
        assert_eq!(list.get(999), Some(&999));
        list.flush();
        assert_eq!(list.get_number(), 0);
    }
}
