fn partition(a: &mut [i32], n: usize) -> usize {
    if n <= 1 {
        return 0;
    }

    let pivot = a[n - 1];

    let mut i: i32 = 0;
    let mut j: i32 = (n - 2) as i32;

    while i <= j {
        while a[i as usize] < pivot {
            i += 1;
        }

        while j>= 0 && a[j as usize] >= pivot {
            j -= 1;
        }

        if i < j {
            a.swap(i as usize, j as usize);
            i += 1;
            j -= 1;
        }
    }
    a.swap(i as usize, n - 1);

    i as usize
}

pub fn quick_sort(a: &mut [i32]) {
    let n = a.len();
    if n <= 1 {
        return;
    }

    let p = partition(a, n);

    let (left, right) = a.split_at_mut(p);

    quick_sort(left);
    quick_sort(&mut right[1..]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_equal() {
        let mut a = vec![7, 7, 7, 7];
        quick_sort(&mut a);
        assert_eq!(a, vec![7, 7, 7, 7]);
    }

    #[test]
    fn simple() {
        let mut a = vec![3, 1, 2];
        quick_sort(&mut a);
        assert_eq!(a, vec![1, 2, 3]);
    }

    #[test]
    fn already_sorted() {
        let mut a = vec![1, 2, 3, 4, 5];
        quick_sort(&mut a);
        assert_eq!(a, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn reverse_sorted() {
        let mut a = vec![5, 4, 3, 2, 1];
        quick_sort(&mut a);
        assert_eq!(a, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn with_duplicates() {
        let mut a = vec![3, 1, 2, 3, 1];
        quick_sort(&mut a);
        assert_eq!(a, vec![1, 1, 2, 3, 3]);
    }

    #[test]
    fn with_negative_numbers() {
        let mut a = vec![0, -1, 5, -3, 2];
        quick_sort(&mut a);
        assert_eq!(a, vec![-3, -1, 0, 2, 5]);
    }

    #[test]
    fn single_element() {
        let mut a = vec![42];
        quick_sort(&mut a);
        assert_eq!(a, vec![42]);
    }

    #[test]
    fn empty_vector() {
        let mut a: Vec<i32> = vec![];
        quick_sort(&mut a);
        assert_eq!(a, vec![]);
    }

    #[test]
    fn two_elements() {
        let mut a = vec![2, 1];
        quick_sort(&mut a);
        assert_eq!(a, vec![1, 2]);
    }

    #[test]
    fn many_elements() {
        let mut a = vec![10, 7, 8, 9, 1, 5];
        quick_sort(&mut a);
        assert_eq!(a, vec![1, 5, 7, 8, 9, 10]);
    }
}
