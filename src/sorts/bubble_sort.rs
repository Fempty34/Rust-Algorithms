fn bubble_sort(a: &mut Vec<i32>) {
    let n = a.len();
    for i in (1..n).rev() {
        for j in 0..i {
            if a[j] > a[j + 1] {
                a.swap(j, j + 1);
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn empty_array() {
        let mut a: Vec<i32> = vec![];
        bubble_sort(&mut a);
        assert_eq!(a, vec![]);
    }

    #[test]
    fn single_element() {
        let mut a = vec![42];
        bubble_sort(&mut a);
        assert_eq!(a, vec![42]);
    }

    #[test]
    fn already_sorted() {
        let mut a = vec![1, 2, 3, 4, 5];
        bubble_sort(&mut a);
        assert_eq!(a, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn reverse_sorted() {
        let mut a = vec![5, 4, 3, 2, 1];
        bubble_sort(&mut a);
        assert_eq!(a, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn with_duplicates() {
        let mut a = vec![3, 1, 2, 3, 1];
        bubble_sort(&mut a);
        assert_eq!(a, vec![1, 1, 2, 3, 3]);
    }

    #[test]
    fn with_negative_numbers() {
        let mut a = vec![0, -10, 5, -3, 8];
        bubble_sort(&mut a);
        assert_eq!(a, vec![-10, -3, 0, 5, 8]);
    }

    #[test]
    fn all_equal_elements() {
        let mut a = vec![7, 7, 7, 7];
        bubble_sort(&mut a);
        assert_eq!(a, vec![7, 7, 7, 7]);
    }

    #[test]
    fn two_elements() {
        let mut a = vec![2, 1];
        bubble_sort(&mut a);
        assert_eq!(a, vec![1, 2]);
    }
}
