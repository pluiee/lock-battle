use std::{
    sync::{Arc, Mutex, RwLock},
    thread,
};

use arc_swap::ArcSwap;
use criterion::{Criterion, criterion_group, criterion_main};

fn spin(count: u64) {
    for i in 0..count {
        std::hint::black_box(i);
    }
}

struct Config {
    threads: usize,
    iters: usize,
    work: u64,
    write_percent: u8,
    data_size: usize,
}

fn bench_mutex(cfg: &Config) {
    let lock = Arc::new(Mutex::new(vec![0u64; cfg.data_size]));

    thread::scope(|s| {
        for _ in 0..cfg.threads {
            let lock = Arc::clone(&lock);
            s.spawn(move || {
                for i in 0..cfg.iters {
                    let is_writer = (i % 100) < cfg.write_percent as _;
                    let mut data = lock.lock().unwrap();
                    if is_writer {
                        data[0] += 1;
                    }
                    spin(cfg.work);
                }
            });
        }
    });
}

fn bench_rwlock(cfg: &Config) {
    let lock = Arc::new(RwLock::new(vec![0u64; cfg.data_size]));
    thread::scope(|s| {
        for _ in 0..cfg.threads {
            let lock = Arc::clone(&lock);
            s.spawn(move || {
                for i in 0..cfg.iters {
                    let is_writer = (i % 100) < cfg.write_percent as _;
                    if is_writer {
                        let mut data = lock.write().unwrap();
                        data[0] += 1;
                        spin(cfg.work);
                    } else {
                        let _data = lock.read().unwrap();
                        spin(cfg.work);
                    }
                }
            });
        }
    });
}

fn bench_arc_swap(cfg: &Config) {
    let lock = Arc::new(ArcSwap::from_pointee(vec![0u64; cfg.data_size]));

    thread::scope(|s| {
        for _ in 0..cfg.threads {
            let lock = Arc::clone(&lock);
            s.spawn(move || {
                for i in 0..cfg.iters {
                    let is_writer = (i % 100) < cfg.write_percent as _;
                    if is_writer {
                        let curr = lock.load();
                        let mut new_data = (**curr).clone();
                        new_data[0] += 1;
                        lock.store(Arc::new(new_data));
                        spin(cfg.work);
                    } else {
                        lock.load();
                        spin(cfg.work);
                    }
                }
            });
        }
    });
}

fn lock_battle(c: &mut Criterion) {
    let configs = [
        // 1) Small data, short work time:
        // Highlights the overhead of the lock mechanism itself.
        // RwLock's complexity in managing read-counts via atomic operations
        // makes it slower than the simpler Mutex when the critical section is nearly empty.
        Config {
            threads: 4,
            iters: 1000000,
            work: 1,
            write_percent: 2,
            data_size: 1,
        },
        // 2) Longer work time:
        // Highlights Mutex's lack of parallelism.
        // As the work inside the lock increases, the cost of "serializing"
        // all threads becomes the bottleneck. RwLock and ArcSwap take the lead
        // by allowing multiple readers to work simultaneously.
        Config {
            threads: 4,
            iters: 1000,
            work: 1000,
            write_percent: 2,
            data_size: 1,
        },
        // 3) Large data:
        // Highlights the downside of ArcSwap's Copy-on-Write strategy.
        // As data size grows, the cost of cloning the entire vector on every
        // write becomes massive. RwLock wins here by allowing in-place
        // mutations while still maintaining parallel read access.
        Config {
            threads: 4,
            iters: 1000,
            work: 1000,
            write_percent: 2,
            data_size: 1_000_000,
        },
    ];

    for cfg in configs {
        let group_name = format!(
            "T{}/I{}/W{}/WP{}/D{}",
            cfg.threads, cfg.iters, cfg.work, cfg.write_percent, cfg.data_size
        );
        let mut group = c.benchmark_group(group_name);

        group.bench_function("Mutex", |b| b.iter(|| bench_mutex(&cfg)));
        group.bench_function("RwLock", |b| b.iter(|| bench_rwlock(&cfg)));
        group.bench_function("ArcSwap", |b| b.iter(|| bench_arc_swap(&cfg)));

        group.finish();
    }
}

criterion_group!(benches, lock_battle);
criterion_main!(benches);
