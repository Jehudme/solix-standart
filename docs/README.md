# Solix Standard Library (`solix-standart`)

> [!TIP]
> Official standard library for the Solix programming language (`v4.0.2`). Start with [01. Getting Started](guide/01_getting_started.md) or browse the [API Reference](api/README.md).

## Packages

| Package | Modules | Description |
| :--- | :--- | :--- |
| [`solix.collections`](api/collections/README.md) | 16 module(s) | Generic containers (`List`, `LinkedList`, `Deque`, `Queue`, `Stack`, `PriorityQueue`, `CircularBuffer`, `HashMap`, `HashSet`, `TreeMap`, `TreeSet`, `BitSet`) and algorithms. |
| [`solix.compress`](api/compress/README.md) | 3 module(s) | Deflate, Gzip, and Zlib compression utilities. |
| [`solix.core`](api/core/README.md) | 7 module(s) | Boxed strings, `StringBuilder`, `Optional`, `Result`, primitive wrappers, core interfaces, and standard exceptions. |
| [`solix.crypto`](api/crypto/README.md) | 3 module(s) | Cryptographic hashing, Base64, and hexadecimal encoding. |
| [`solix.io`](api/io/README.md) | 12 module(s) | Console, filesystem paths, directories, files, streams, and buffered readers/writers. |
| [`solix.json`](api/json/README.md) | 1 module(s) | DOM parsing, JSON pointers, builders, and serialization (`JsonValue`). |
| [`solix.math`](api/math/README.md) | 2 module(s) | Scalar math functions, constants, and pseudorandom number generation (`Random`). |
| [`solix.net`](api/net/README.md) | 5 module(s) | TCP/UDP sockets, HTTP client, and network exceptions. |
| [`solix.sync`](api/sync/README.md) | 6 module(s) | High-level concurrency primitives (`Channel`, `ThreadPool`, `Semaphore`, `Barrier`, `Once`, `OnceLock`). |
| [`solix.system`](api/system/README.md) | 6 module(s) | Environment variables, subprocess execution, console helpers, and VM metrics. |
| [`solix.time`](api/time/README.md) | 4 module(s) | Durations, monotonic instants, wall-clock `DateTime`, and `Stopwatch`. |
