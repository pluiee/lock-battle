# Lock Battle: Mutex vs. RwLock vs. ArcSwap

This project benchmarks the performance of various synchronization primitives in Rust under different workload scenarios. The experiments were conducted on an **Apple M1 Air (8-core)**. 

## Purpose
The goal is to identify the sweet spot for each lock type by varying three key factors.

- **Critical Section Length (`work`)**: How long a thread holds the lock.

- **Data Size (`data_size`)**: The memory overhead of the shared data.

- **Read/Write Ratio (`write_percent`)**: The frequency of mutations vs. lookups.

## Benchmark Scenarios

### 1. Micro-Work

Highlights the internal logic overhead of the lock itself. Mutex and Atomic operations usually win here, as RwLock's complex read-count management becomes a bottleneck.

### 2. Parallelism Advantage

Highlights Mutex's lack of parallelism. As the work inside the lock increases, the cost of serializing all threads becomes the bottleneck. RwLock and ArcSwap take the lead by allowing multiple readers to work simultaneously.

### 3. Copy-on-Write Penalty

Highlights the downside of ArcSwap's Copy-on-Write strategy. At this scale, cloning the entire vector on every write is extremely expensive. RwLock wins by allowing in-place mutations while maintaining parallel read access.

## How to Run
```bash
cargo bench

# Results available at
# target/criterion/report/index.html
```

## Reference
Inspired by [
Jane Street Tech Talks: The Cost of Concurrency Coordination with Jon Gjengset](https://www.youtube.com/watch?v=tND-wBBZ8RY).