# 02. Working with Collections

> [!TIP]
> Pick the right container for the job: `List` for indexed arrays, `HashMap`/`HashSet` for fast lookups, `TreeMap`/`TreeSet` for sorted keys, `Queue`/`Stack`/`Deque` for ordered pipelines, and `PriorityQueue` for scheduling.

## 1. Choosing the Right Collection

| Need | Collection | Typical Lookup / Insert |
| :--- | :--- | :--- |
| Dynamic indexed array | `List<T>` | `O(1)` index, amortized `O(1)` push |
| Doubly linked ends | `LinkedList<T>` | `O(1)` push/pop front & back |
| Ring buffer / FIFO / LIFO | `Deque<T>`, `Queue<T>`, `Stack<T>`, `CircularBuffer<T>` | `O(1)` ends |
| Fast key → value lookup | `HashMap<K, V>` | Average `O(1)` |
| Sorted key → value lookup | `TreeMap<K, V>` | `O(log n)` |
| Unique items (hash / sorted) | `HashSet<T>`, `TreeSet<T>` | Average `O(1)` / `O(log n)` |
| Highest/lowest priority first | `PriorityQueue<T>` | `O(log n)` push/pop |
| Compact boolean flags | `BitSet` | `O(1)` bit test/set |

## 2. Tutorial: `List`, `HashMap`, and `HashSet`

```solix
package guide.collections;

import solix.collections.HashMap;
import solix.collections.HashSet;
import solix.collections.List;
import solix.io.Console;

public class Main {
    public static int32 main() {
        List<int32> scores = new List<int32>();
        scores.add(10);
        scores.add(25);
        scores.add(40);
        Console::println("first=" + scores.get(0) + " size=" + scores.size());

        HashMap<string, int32> leaderboard = new HashMap<string, int32>();
        leaderboard.put("Ada", 95);
        leaderboard.put("Linus", 88);
        int32 grace = leaderboard.get_or_default("Grace", 0);
        Console::println("ada=" + leaderboard.get("Ada") + " grace=" + grace);

        HashSet<int32> unique_ids = new HashSet<int32>();
        unique_ids.add(7);
        unique_ids.add(7);
        unique_ids.add(9);
        Console::println("unique=" + unique_ids.size());
        return 0;
    }
}
```

**Expected Output:**
```text
first=10 size=3
ada=95 grace=0
unique=2
```

## 3. Common Pitfalls

> [!WARNING]
> Calling `HashMap::get(key)` for a missing key may return the default value or fail depending on the type—check `contains_key(key)` or prefer `get_or_default(key, fallback)`.

> [!NOTE]
> When storing custom class keys in `HashMap` or `HashSet`, pass custom `hasher` and `key_equality` function pointers to the constructor or implement `IHashable` and `IEquatable<T>`.

See the full [Collections API Reference](../api/collections/README.md) for complexity guarantees and every method.
