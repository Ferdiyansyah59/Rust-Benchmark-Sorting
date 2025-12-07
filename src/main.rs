use std::time::Instant;
use rayon::prelude::*;
use rand::Rng;
mod parallel_merge;
mod merge_sort;
mod quick_sort;


fn generate_random_vec(size: usize) -> Vec<i32> {
    let mut rng = rand::thread_rng();
    (0..size).map(|_| rng.gen_range(1..1000000)).collect()
}

fn main() {
    let data_size = 5_000_000;
    println!("Generating {} random numbers...", data_size);
    let data = generate_random_vec(data_size);

    // Benchmark standard Rust Sort
    let mut data_std = data.clone();
    let start = Instant::now();
    data_std.sort();
    println!("Standard Rust Sort: {:?}", start.elapsed());

    // Paralel Merge Sort
    let mut data_par = data.clone();
    let start = Instant::now();
    parallel_merge::parallel_merge_sort(&mut data_par);
    println!("Parallel Merge Sort: {:?}", start.elapsed());


    // Merge Sort
    let data_mg = data.clone();
    let start = Instant::now();
    merge_sort::merge_sort(&data_mg);
    println!("Merge Sort: {:?}", start.elapsed());

    //Quick sort
    let data_quick = data.clone();
    let start = Instant::now();
    quick_sort::quick_sort(data_quick);
    println!("Quick Sort: {:?}", start.elapsed())



}
