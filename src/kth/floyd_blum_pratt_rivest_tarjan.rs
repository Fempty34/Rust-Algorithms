pub fn floyd_blum_pratt_rivest_tarjan(a: &mut [i32], k: usize) -> i32 {
    let n = a.len();
    if n <= 5 {
        a.sort();
        return a[k];
    }
    let mut medians: Vec<i32> = Vec::new();

    let mut buff: Vec<i32> = Vec::new();
    for i in 0..n {
        buff.push(a[i]);
        if buff.len() == 5 {
            buff.sort();
            medians.push(buff[buff.len() / 2]);
            buff.clear();
        }
    }
    if !buff.is_empty() {
        buff.sort();
        medians.push(buff[buff.len() / 2]);
    }

    let m = medians.len() / 2;
    let pivot = floyd_blum_pratt_rivest_tarjan(&mut medians, m);

    let mut l: usize = 0;
    let mut m: usize = 0;
    let mut r: usize = n;
    while m < r {
        if a[m] < pivot {
            a.swap(l, m);
            l += 1;
            m += 1;
        } else if a[m] > pivot {
            r -= 1;
            a.swap(m, r);
        } else {
            m += 1;
        }
    }

    if k < l {
        floyd_blum_pratt_rivest_tarjan(&mut a[..l], k)
    } else if k < m {
        pivot
    } else {
        floyd_blum_pratt_rivest_tarjan(&mut a[m..], k - m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kth_by_sort(mut a: Vec<i32>, k: usize) -> i32 {
        a.sort();
        a[k]
    }

    #[test]
    fn single_element() {
        let mut a = vec![42];
        let res = floyd_blum_pratt_rivest_tarjan(&mut a, 0);
        assert_eq!(res, 42);
    }

    #[test]
    fn simple_case() {
        let mut a = vec![3, 1, 2];
        let res = floyd_blum_pratt_rivest_tarjan(&mut a, 1);
        assert_eq!(res, 2);
    }

    #[test]
    fn already_sorted() {
        let a = vec![1, 2, 3, 4, 5];
        for k in 0..a.len() {
            let res = floyd_blum_pratt_rivest_tarjan(&mut a.clone(), k);
            assert_eq!(res, a[k]);
        }
    }

    #[test]
    fn reverse_sorted() {
        let a = vec![5, 4, 3, 2, 1];
        for k in 0..a.len() {
            let res = floyd_blum_pratt_rivest_tarjan(&mut a.clone(), k);
            assert_eq!(res, kth_by_sort(a.clone(), k));
        }
    }

    #[test]
    fn with_duplicates() {
        let a = vec![3, 1, 2, 3, 1];
        for k in 0..a.len() {
            let res = floyd_blum_pratt_rivest_tarjan(&mut a.clone(), k);
            assert_eq!(res, kth_by_sort(a.clone(), k));
        }
    }

    #[test]
    fn with_negative_numbers() {
        let a = vec![0, -5, 3, -1, 2];
        for k in 0..a.len() {
            let res = floyd_blum_pratt_rivest_tarjan(&mut a.clone(), k);
            assert_eq!(res, kth_by_sort(a.clone(), k));
        }
    }

    #[test]
    fn all_equal() {
        let a = vec![7, 7, 7, 7, 7];
        for k in 0..a.len() {
            let res = floyd_blum_pratt_rivest_tarjan(&mut a.clone(), k);
            assert_eq!(res, 7);
        }
    }

    #[test]
    fn larger_input() {
        let a = vec![10, 7, 8, 9, 1, 5, 3, 2, 6, 4];
        for k in 0..a.len() {
            let res = floyd_blum_pratt_rivest_tarjan(&mut a.clone(), k);
            assert_eq!(res, kth_by_sort(a.clone(), k));
        }
    }
}
