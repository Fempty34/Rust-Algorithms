pub fn merge_sort(a: &mut Vec<i32>) {
    let n = a.len();
    if n == 0 {
        return;
    }
    let k = (n as f32).log2() as usize;
    let m = 2u32.pow(k as u32) as usize;

    let mut b: Vec<Vec<i32>> = Vec::with_capacity(m);
    for i in 0..m {
        b.push(vec![a[i]]);
    }

    let mut tail = a.split_off(m);

    let merge = |left: &Vec<i32>, right: &Vec<i32>| -> Vec<i32> {
        let mut res = Vec::with_capacity(left.len() + right.len());

        let (mut i, mut j) = (0, 0);

        while i < left.len() && j < right.len() {
            if left[i] < right[j] {
                res.push(left[i]);
                i += 1;
            } else {
                res.push(right[j]);
                j += 1;
            }
        }

        while i < left.len() {
            res.push(left[i]);
            i += 1;
        }

        while j < right.len() {
            res.push(right[j]);
            j += 1;
        }

        res
    };

    let mut next: Vec<Vec<i32>> = Vec::new();
    for _ in 0..k {
        while !b.is_empty() {
            let x = b.pop().unwrap();
            let y = b.pop().unwrap();

            next.push(merge(&x, &y));
        }
        b = next.clone();
    }

    merge_sort(&mut tail);

    merge(&b[0], &tail);
}
