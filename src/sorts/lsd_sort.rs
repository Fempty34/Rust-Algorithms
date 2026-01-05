pub fn pocket_sort(a: &mut Vec<i32>, bit: usize) {
    let f = |x: &i32| -> usize { if (*x & (1 << bit)) != 0 { 1 } else { 0 } };
    let n = a.len();
    let mut c = [0, 0];
    for x in a.iter() {
        c[f(x)] += 1;
    }

    c[1] = c[0];
    c[0] = 0;

    let mut b: Vec<i32> = vec![0; n];
    for x in a.iter() {
        b[c[f(x)]] = *x;
        c[f(x)] += 1;
    }

    *a = b;
}

pub fn lsd_sort(a: &mut Vec<i32>) {
    for r in 0..32 {
        pocket_sort(a, r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple() {
        let mut a = vec![3, 1, 2];
        lsd_sort(&mut a);
        assert_eq!(a, vec![1, 2, 3]);
    }

    #[test]
    fn already_sorted() {
        let mut a = vec![0, 1, 2, 3, 4];
        lsd_sort(&mut a);
        assert_eq!(a, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn reverse_sorted() {
        let mut a = vec![4, 3, 2, 1, 0];
        lsd_sort(&mut a);
        assert_eq!(a, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn with_duplicates() {
        let mut a = vec![3, 1, 2, 3, 1];
        lsd_sort(&mut a);
        assert_eq!(a, vec![1, 1, 2, 3, 3]);
    }

    #[test]
    fn single_element() {
        let mut a = vec![42];
        lsd_sort(&mut a);
        assert_eq!(a, vec![42]);
    }

    #[test]
    fn all_equal() {
        let mut a = vec![7, 7, 7, 7];
        lsd_sort(&mut a);
        assert_eq!(a, vec![7, 7, 7, 7]);
    }

    #[test]
    fn empty_vector() {
        let mut a: Vec<i32> = vec![];
        lsd_sort(&mut a);
        assert_eq!(a, vec![]);
    }

    #[test]
    fn mixed_small_numbers() {
        let mut a = vec![5, 2, 8, 1, 3];
        lsd_sort(&mut a);
        assert_eq!(a, vec![1, 2, 3, 5, 8]);
    }
}
