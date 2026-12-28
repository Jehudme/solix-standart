# `solix.collections`

> [!NOTE]
> Package: `solix.collections` · Source directory: `src/collections/` · 16 modules

Generic containers, set/map abstractions, bit arrays, iteration contracts, and in-place list algorithms for Solix programs.

## Choosing a Collection

Use this table to pick the right container for your access pattern and ordering requirements. All complexities are verified directly from the implementations in `src/collections/`.

| Collection | Structure | Access by Index | Search / Lookup | Insert / Remove (Ends) | Insert / Remove (Middle) | Ordering |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| [`List<T>`](List.md) | Resizable contiguous array | $O(1)$ | $O(n)$ | $O(1)$ amortized at back; $O(n)$ at front | $O(n)$ | Insertion order |
| [`LinkedList<T>`](LinkedList.md) | Doubly linked list (`weak` prev) | $O(n)$ (max $n/2$ hops) | $O(n)$ | $O(1)$ at both ends | $O(n)$ | Insertion order |
| [`Deque<T>`](Deque.md) | Resizable circular array | $O(1)$ | $O(n)$ | $O(1)$ amortized at both ends | $O(n)$ (`remove`) | Insertion / double-ended |
| [`Queue<T>`](Queue.md) | FIFO adapter over `Deque<T>` | — | $O(n)$ | $O(1)$ amortized enqueue; $O(1)$ dequeue | $O(n)$ (`remove`) | FIFO (front to back) |
| [`Stack<T>`](Stack.md) | LIFO adapter over `List<T>` | $O(1)$ (bottom-to-top) | $O(n)$ | $O(1)$ amortized push; $O(1)$ pop | $O(n)$ (`remove`) | LIFO iteration; bottom-to-top indexing |
| [`CircularBuffer<T>`](CircularBuffer.md) | Fixed-size overwriting ring buffer | $O(1)$ (oldest = `0`) | $O(n)$ | $O(1)$ write (overwrites oldest when full) / read | $O(n)$ (`remove`) | Oldest to newest |
| [`PriorityQueue<T>`](PriorityQueue.md) | Binary min-heap over `List<T>` | — | $O(n)$ | $O(\log n)$ enqueue / dequeue; $O(1)$ peek | — | Min-priority at root; **heap order** on iteration |
| [`HashMap<K, V>`](HashMap.md) | Separate-chaining hash table (LF `0.75`) | — | $O(1)$ avg / $O(n)$ worst | $O(1)$ avg put / remove | — | Unspecified bucket order |
| [`HashSet<T>`](HashSet.md) | Adapter over `HashMap<T, bool>` | — | $O(1)$ avg / $O(n)$ worst | $O(1)$ avg add / remove | — | Unspecified bucket order |
| [`TreeMap<K, V>`](TreeMap.md) | Self-balancing AVL tree | — | $O(\log n)$ worst | $O(\log n)$ worst put / remove | — | Sorted by key |
| [`TreeSet<T>`](TreeSet.md) | Adapter over `TreeMap<T, bool>` | — | $O(\log n)$ worst | $O(\log n)$ worst add / remove | — | Sorted by element |
| [`BitSet`](BitSet.md) | Dynamic `int64[]` bit vector | $O(1)$ bit read/write | $O(\text{words})$ scan | $O(1)$ amortized set/flip | — | Bit index ascending |

> [!TIP]
> Start with [`List<T>`](List.md) for sequences, [`Deque<T>`](Deque.md) for double-ended or FIFO workloads, [`HashMap<K, V>`](HashMap.md) / [`HashSet<T>`](HashSet.md) for fast unordered lookup, and [`TreeMap<K, V>`](TreeMap.md) / [`TreeSet<T>`](TreeSet.md) when you need sorted keys or floor/ceiling/range queries.

> [!WARNING]
> None of the containers in `solix.collections` are synchronized for concurrent mutation across threads. External locking is required when sharing a mutable collection between threads.

## Interface Hierarchy

```text
IIterator<T>
IStringable (solix.core)
├── IMap<K, V>
└── IIterable<T>
    └── IReadOnlyCollection<T>
        ├── ISet<T>              (add returns bool)
        ├── PriorityQueue<T>     (implements IReadOnlyCollection directly)
        └── ICollection<T>       (add returns void)
            ├── IList<T>         (List, LinkedList)
            ├── IDeque<T>        (Deque, LinkedList)
            ├── Queue<T>
            ├── Stack<T>
            └── CircularBuffer<T>
```

> [!NOTE]
> `ISet<T>` intentionally extends `IReadOnlyCollection<T>` instead of `ICollection<T>` because `ISet<T>.add(T)` returns `bool` (indicating whether the element was newly inserted), whereas `ICollection<T>.add(T)` returns `void`. `IMap<K, V>` extends only `IStringable` and exposes snapshot lists via `keys()`, `values()`, and `entries()`.

## Modules

| Module | Public Declarations | Summary |
| :--- | :--- | :--- |
| [`Algorithms`](Algorithms.md) | `Algorithms` | Static in-place sorting (QuickSort), binary search, reverse, swap, fill, copy, min/max, equality, sortedness check, and Fisher–Yates shuffle for `List<T>`. |
| [`BitSet`](BitSet.md) | `BitSet` | Dynamically growing vector of 64-bit words supporting bitwise set operations and fast bit scanning. |
| [`CircularBuffer`](CircularBuffer.md) | `CircularBufferIterator<T>`, `CircularBuffer<T>` | Fixed-capacity FIFO ring buffer that overwrites the oldest item when full. |
| [`Collections`](Collections.md) | `Collections` | Shared equality, comparison, and formatting helpers used across all collections. |
| [`Deque`](Deque.md) | `DequeIterator<T>`, `Deque<T>` | Double-ended queue backed by a resizable circular array buffer. |
| [`HashMap`](HashMap.md) | `HashMap<K, V>` *(internal: `HashMapEntry<K, V>`)* | Unordered key-value map using separate chaining, 0.75 load factor, and optional custom hasher/equality callbacks. |
| [`HashSet`](HashSet.md) | `HashSetIterator<T>`, `HashSet<T>` | Unordered mathematical set backed by `HashMap<T, bool>` with snapshot iteration. |
| [`Interfaces`](Interfaces.md) | `IIterator<T>`, `IIterable<T>`, `IReadOnlyCollection<T>`, `ICollection<T>`, `IList<T>`, `IDeque<T>`, `ISet<T>`, `IMap<K, V>` | Core iteration, collection, sequence, deque, set, and map interface contracts. |
| [`KeyValuePair`](KeyValuePair.md) | `KeyValuePair<K, V>` | Simple mutable key-value entry returned by `IMap<K, V>.entries()`. |
| [`LinkedList`](LinkedList.md) | `LinkedListNode<T>`, `LinkedListIterator<T>`, `LinkedList<T>` | Doubly linked list using `weak` back-pointers and $O(1)$ head/tail operations. |
| [`List`](List.md) | `ListIterator<T>`, `List<T>` | Resizable array list with operator indexing and functional transforms (`filter`, `map`, `reduce`, `find`, `any`, `all`). |
| [`PriorityQueue`](PriorityQueue.md) | `PriorityQueueIterator<T>`, `PriorityQueue<T>` | Binary min-heap supporting natural ordering or custom comparators. |
| [`Queue`](Queue.md) | `Queue<T>` | FIFO queue adapter backed by `Deque<T>`. |
| [`Stack`](Stack.md) | `StackIterator<T>`, `Stack<T>` | LIFO stack adapter backed by `List<T>`. |
| [`TreeMap`](TreeMap.md) | `TreeMap<K, V>` *(internal: `TreeMapNode<K, V>`)* | Sorted key-value map implemented as a height-balanced AVL tree with neighbor queries. |
| [`TreeSet`](TreeSet.md) | `TreeSetIterator<T>`, `TreeSet<T>` | Sorted mathematical set backed by `TreeMap<T, bool>` with range subsetting. |

## Equality, Hashing, and Comparison

- Most containers delegate default equality checks to [`Collections::are_equal<T>`](Collections.md) (identity `==`, `null`, `String.equals`, or `IEquatable<T>.equals`). Reference types that do not implement `IEquatable<T>` fall back to reference identity only.
- Ordered structures (`TreeMap`, `TreeSet`, `PriorityQueue`) accept an optional comparator `int32(*)(T, T)` returning negative if the first argument precedes the second, `0` if equal, or positive otherwise. When omitted, they use [`Collections::compare_values<T>`](Collections.md).
- `HashMap` and `HashSet` accept optional `int32(*)(K)` hasher and `bool(*)(K, K)` equality callbacks, and support `null` keys (always hashed to `0`).
