use rayon::prelude::*;

pub fn parallel_merge_sort<T: Ord + Send + Sync + Clone>(arr: &mut [T]) {
    if arr.len() <= 1 {
        return; // Kasus dasar: array dengan panjang 0 atau 1 sudah terurut
    }

    let mid = arr.len() / 2;
    let len = arr.len();
    let (left, right) = arr.split_at_mut(mid);

    // Mengurutkan bagian-bagian secara paralel
    rayon::join(
        || parallel_merge_sort(left),
        || parallel_merge_sort(right),
    );

    let mut sorted = Vec::with_capacity(len);
    merge(left, right, &mut sorted);

    // Menyalin elemen yang sudah terurut kembali ke array asli
    for (i, elem) in sorted.into_iter().enumerate() {
        arr[i] = elem;
    }
}

fn merge<T: Ord + Clone>(left: &[T], right: &[T], merged: &mut Vec<T>) {
    // (Isi fungsi merge sama dengan implementasi sebelumnya)
    let mut left_iter = left.iter();
    let mut right_iter = right.iter();

    let mut left_val = left_iter.next();
    let mut right_val = right_iter.next();

    while left_val.is_some() && right_val.is_some() {
        if left_val < right_val {
            merged.push(left_val.take().unwrap().clone());
            left_val = left_iter.next();
        } else {
            merged.push(right_val.take().unwrap().clone());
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