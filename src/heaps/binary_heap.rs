pub struct BinaryHeap {
    a: Vec<i32>,
}

impl BinaryHeap {
    pub fn new() -> Self {
        Self { a: Vec::new() }
    }

    fn sift_up(&mut self, v: usize) {
        if v == 0 {
            return;
        }
        let parent = (v - 1) / 2;
        if self.a[parent] < self.a[v] {
            self.a.swap(v, parent);
            self.sift_up(parent);
        }
    }

    fn sift_down(&mut self, v: usize) {
        let left = v * 2 + 1;
        let right = v * 2 + 2;

        let mut largest = v;
        let n = self.a.len();

        if left < n && self.a[largest] < self.a[left] {
            largest = left;
        }
        if right < n && self.a[largest] < self.a[right] {
            largest = right;
        }

        if largest != v {
            self.a.swap(v, largest);
            self.sift_down(largest);
        }
    }

    pub fn insert(&mut self, value: i32) {
        self.a.push(value);
        self.sift_up(self.a.len() - 1);
    }
}

impl From<Vec<i32>> for BinaryHeap {
    fn from(arr: Vec<i32>) -> Self {
        let n: usize = arr.len();
        let mut heap = Self { a: arr };

        for i in (0..=((n / 2).saturating_sub(1))).rev() {
            heap.sift_down(i);
        }

        heap
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_single() {
        let mut h = BinaryHeap::new();
        h.insert(5);
        assert_eq!(h.a, vec![5]);
    }

    #[test]
    fn insert_multiple() {
        let mut h = BinaryHeap::new();
        h.insert(3);
        h.insert(1);
        h.insert(5);
        h.insert(2);

        assert_eq!(h.a[0], 5);
    }

    #[test]
    fn heap_property_after_inserts() {
        let mut h = BinaryHeap::new();
        let values = vec![10, 4, 7, 1, 3, 9];

        for v in values {
            h.insert(v);
        }

        for i in 0..h.a.len() {
            let left = 2 * i + 1;
            let right = 2 * i + 2;

            if left < h.a.len() {
                assert!(h.a[i] >= h.a[left]);
            }
            if right < h.a.len() {
                assert!(h.a[i] >= h.a[right]);
            }
        }
    }

    #[test]
    fn from_vec_basic() {
        let h = BinaryHeap::from(vec![3, 1, 4, 2]);
        assert_eq!(h.a[0], 4);
    }

    #[test]
    fn from_vec_already_heap() {
        let h = BinaryHeap::from(vec![10, 5, 7, 2, 3]);
        assert_eq!(h.a[0], 10);
    }

    #[test]
    fn from_vec_reverse_sorted() {
        let h = BinaryHeap::from(vec![1, 2, 3, 4, 5]);
        assert_eq!(h.a[0], 5);
    }

    #[test]
    fn from_vec_with_duplicates() {
        let h = BinaryHeap::from(vec![2, 1, 2, 1, 2]);
        assert_eq!(h.a[0], 2);
    }

    #[test]
    fn from_vec_single_element() {
        let h = BinaryHeap::from(vec![42]);
        assert_eq!(h.a, vec![42]);
    }

    #[test]
    fn insert_after_from_vec() {
        let mut h = BinaryHeap::from(vec![3, 1, 4]);
        h.insert(10);
        assert_eq!(h.a[0], 10);
    }

    #[test]
    fn from_empty_vec() {
        let h = BinaryHeap::from(vec![]);
        assert!(h.a.is_empty());
    }
}
