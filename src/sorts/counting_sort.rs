pub fn counting_sort(a: &mut Vec<u32>) {
    if a.is_empty() {
        return;
    }
    
    let mx = *a.iter().max().unwrap() as usize;
    let mut b = vec![0; mx + 1];
    
    for &x in a.iter() {
        b[x as usize] += 1;
    }

    a.clear();
    for i in 0..=mx {
        while b[i] > 0 {
            a.push(i as u32);
            b[i] -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple() {
        let mut a = vec![3, 2, 1];
        counting_sort(&mut a);
        assert_eq!(a, vec![1, 2, 3]);
    }

    #[test]
    fn already_sorted() {
        let mut a = vec![0, 1, 2, 3, 4];
        counting_sort(&mut a);
        assert_eq!(a, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn reverse_sorted() {
        let mut a = vec![4, 3, 2, 1, 0];
        counting_sort(&mut a);
        assert_eq!(a, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn with_duplicates() {
        let mut a = vec![3, 1, 2, 3, 1];
        counting_sort(&mut a);
        assert_eq!(a, vec![1, 1, 2, 3, 3]);
    }

    #[test]
    fn single_element() {
        let mut a = vec![5];
        counting_sort(&mut a);
        assert_eq!(a, vec![5]);
    }

    #[test]
    fn all_equal() {
        let mut a = vec![2, 2, 2, 2];
        counting_sort(&mut a);
        assert_eq!(a, vec![2, 2, 2, 2]);
    }

    #[test]
    fn contains_zero() {
        let mut a = vec![0, 3, 1, 0, 2];
        counting_sort(&mut a);
        assert_eq!(a, vec![0, 0, 1, 2, 3]);
    }
}


