pub fn merge_sort<T: Ord + Clone>(arr: &[T]) -> Vec<T> {
    let len = arr.len();
    if len <= 1 {
        return arr.to_vec(); // Kasus dasar: array dengan panjang 0 atau 1 sudah terurut
    }

    let mid = len / 2;
    let left = &arr[0..mid];
    let right = &arr[mid..];

    let mut left_sorted = merge_sort(left);
    let mut right_sorted = merge_sort(right);

    let mut merged = Vec::with_capacity(len);
    merge(&mut left_sorted, &mut right_sorted, &mut merged);

    merged
}

fn merge<T: Ord + Clone>(left: &mut Vec<T>, right: &mut Vec<T>, merged: &mut Vec<T>) {
    let mut left_iter = left.iter();
    let mut right_iter = right.iter();

    let mut left_val = left_iter.next();
    let mut right_val = right_iter.next();

    while left_val.is_some() && right_val.is_some() {
        if left_val < right_val {
            merged.push(left_val.cloned().unwrap());
            left_val = left_iter.next();
        } else {
            merged.push(right_val.cloned().unwrap());
            right_val = right_iter.next();
        }
    }

    while let Some(val) = left_val {
        merged.push(val.clone());
        left_val = left_iter.next();
    }

    while let Some(val) = right_val {
        merged.push(val.clone());
        right_val = right_iter.next();
    }
}