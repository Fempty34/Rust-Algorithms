pub fn selection_sort(a: &mut Vec<i32>) {
    let n = a.len();
    for i in 0..n {
        let mut mn = a[i];
        let mut index = i;
        for j in i..n {
            if a[j] < mn {
                mn = a[j];
                index = j;
            }
        }
        a.swap(i, index);
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn empty_array() {
        let mut a: Vec<i32> = vec![];
        selection_sort(&mut a);
        assert_eq!(a, vec![]);
    }

    #[test]
    fn single_element() {
        let mut a = vec![42];
        selection_sort(&mut a);
        assert_eq!(a, vec![42]);
    }

    #[test]
    fn already_sorted() {
        let mut a = vec![1, 2, 3, 4, 5];
        selection_sort(&mut a);
        assert_eq!(a, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn reverse_sorted() {
        let mut a = vec![5, 4, 3, 2, 1];
        selection_sort(&mut a);
        assert_eq!(a, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn with_duplicates() {
        let mut a = vec![3, 1, 2, 3, 1];
        selection_sort(&mut a);
        assert_eq!(a, vec![1, 1, 2, 3, 3]);
    }

    #[test]
    fn with_negative_numbers() {
        let mut a = vec![0, -10, 5, -3, 8];
        selection_sort(&mut a);
        assert_eq!(a, vec![-10, -3, 0, 5, 8]);
    }

    #[test]
    fn all_equal_elements() {
        let mut a = vec![7, 7, 7, 7];
        selection_sort(&mut a);
        assert_eq!(a, vec![7, 7, 7, 7]);
    }

    #[test]
    fn two_elements() {
        let mut a = vec![2, 1];
        selection_sort(&mut a);
        assert_eq!(a, vec![1, 2]);
    }
}