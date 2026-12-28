# Solix Standard Library (`solix-standart`)

> [!TIP]
> Official standard library for Solix (`v4.0.2`). Start with the step-by-step [User Guides](guide/README.md) or browse the in-depth [API Reference](api/README.md).

## Start Here

- **Tutorials:** [01. Getting Started](guide/01_getting_started.md) → [02. Collections](guide/02_collections.md) → [03. Optional, Result & Exceptions](guide/03_optional_result_and_errors.md) → [04. Files & Streams](guide/04_files_streams_and_console.md)
- **Full Guides:** [User Guides Index](guide/README.md) (8 tutorials)
- **API Reference:** [API Reference Index](api/README.md) (11 packages, 65 modules)

## Packages

| Package | Description |
| :--- | :--- |
| [`solix.core`](api/core/README.md) | Boxed `String`, `StringBuilder`, `Optional`, `Result`, primitive wrappers, core interfaces, and exceptions |
| [`solix.collections`](api/collections/README.md) | Generic containers (`List`, `LinkedList`, `Deque`, `Queue`, `Stack`, `PriorityQueue`, `CircularBuffer`, `HashMap`, `HashSet`, `TreeMap`, `TreeSet`, `BitSet`) and algorithms |
| [`solix.io`](api/io/README.md) | `Console`, `Path`, `Directory`, `File`, `FileStream`, `MemoryStream`, `BufferedReader`, `StreamReader`, `StreamWriter`, `Resource` |
| [`solix.json`](api/json/README.md) | DOM parsing, JSON Pointer lookup, builders, and serialization (`JsonValue`) |
| [`solix.math`](api/math/README.md) | Math functions, constants, and `Random` PRNG |
| [`solix.net`](api/net/README.md) | `TcpListener`, `TcpStream`, `UdpSocket`, `HttpClient`, and `NetworkException` |
| [`solix.sync`](api/sync/README.md) | `Channel`, `ThreadPool`, `Semaphore`, `Barrier`, `Once`, and `OnceLock` |
| [`solix.system`](api/system/README.md) | `Environment`, `Process`, `ProcessResult`, `Console`, `Vm`, and `VmMetrics` |
| [`solix.time`](api/time/README.md) | `Duration`, `Instant`, `DateTime`, and `Stopwatch` |
| [`solix.crypto`](api/crypto/README.md) | `Hash`, `Base64`, and `Hex` |
| [`solix.compress`](api/compress/README.md) | `Deflate`, `Gzip`, and `Zlib` |
