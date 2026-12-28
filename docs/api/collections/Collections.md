# `Collections`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/Collections.slx`

## Overview

`Collections` is a static utility class providing the default equality, ordering, and string-formatting routines shared across `solix.collections`. Containers such as `List`, `LinkedList`, `Deque`, `CircularBuffer`, `HashMap`, `TreeMap`, and `PriorityQueue` delegate to these methods whenever no custom callback is supplied.

- **Use `Collections::are_equal<T>`** when you need null-safe equality that respects `String` and `IEquatable<T>`.
- **Use `Collections::compare_values<T>`** for null-safe total ordering on `String`, `IComparable<T>`, or primitive types supporting `<` / `>`.
- **Use `Collections::to_string<T>`** to format any `IIterable<T>` as `"[e1, e2, ...]"`.

> [!WARNING]
> `Collections::are_equal<T>` falls back to `false` (not structural equality) for non-`String` values that are neither `==` nor an instance of `IEquatable<T>`. If you store custom reference objects in collections and search with `contains`, `index_of`, or `remove`, make sure they implement `IEquatable<T>` or pass a custom equality function where supported (e.g., `HashMap` / `HashSet`).

---

## Class `Collections`

```solix
public class Collections
```

Contains only `public static` helper methods; no instance state is maintained.

### Static Methods

#### `are_equal<T>(T first_item, T second_item)`
```solix
public static bool are_equal<T>(T first_item, T second_item)
```
Tests whether two values of type `T` are equal using the following precedence:
1. If `first_item == second_item` (same reference or equal primitive value), returns `true`.
2. If either argument is `null`, returns `false`.
3. If both arguments are `instanceof String`, delegates to `((String)first_item).equals((String)second_item)`.
4. If `first_item instanceof IEquatable`, delegates to `((IEquatable<T>)first_item).equals(second_item)`.
5. Otherwise, returns `false`.

- **Parameters:** `first_item`, `second_item` — values to compare (either or both may be `null`).
- **Returns:** `true` if the two values are considered equal; `false` otherwise.
- **Complexity:** $O(1)$ for primitives/identity; depends on `equals` implementation for `String` ($O(\min(|a|, |b|))$) or `IEquatable<T>`.

> [!NOTE]
> Step 4 only checks `first_item instanceof IEquatable` and casts `first_item` to `IEquatable<T>`. Ensure `equals` handles potentially heterogeneous or incompatible inputs gracefully if used with mixed types.

#### `compare_values<T>(T first_item, T second_item)`
```solix
public static int32 compare_values<T>(T first_item, T second_item)
```
Compares two values for ordering using the following precedence:
1. If `first_item == second_item`, returns `0`.
2. If `first_item == null`, returns `-1` (`null` sorts before all non-null values).
3. If `second_item == null`, returns `1`.
4. If both arguments are `instanceof String`, delegates to `((String)first_item).compare_to((String)second_item)`.
5. If `first_item instanceof IComparable`, delegates to `((IComparable<T>)first_item).compare_to(second_item)`.
6. If `first_item < second_item`, returns `-1`; if `first_item > second_item`, returns `1`.
7. Otherwise, returns `0`.

- **Parameters:** `first_item`, `second_item` — values to compare (either or both may be `null`).
- **Returns:** Negative (`-1` or `compare_to < 0`) if `first_item < second_item`, `0` if equal, positive (`1` or `compare_to > 0`) if `first_item > second_item`.
- **Complexity:** $O(1)$ for primitives; depends on `compare_to` for `String` and `IComparable<T>`.

> [!NOTE]
> `Collections::compare_values` treats `null` as **smaller** than every non-null value (so `null` sorts first in `TreeMap` and `TreeSet`). By contrast, [`PriorityQueue`](PriorityQueue.md) explicitly checks for `null` before calling `compare_values` and places `null` at the **lowest priority** (dequeued last).

#### `to_string<T>(IIterable<T> collection)`
```solix
public static String to_string<T>(IIterable<T> collection)
```
Formats any `IIterable<T>` into a bracketed, comma-and-space-separated string such as `"[1, 2, 3]"`.
- **Parameters:** `collection` — iterable to format.
- **Returns:** `"null"` if `collection == null`; `"[]"` if empty or if `collection.iterator()` returns `null`; otherwise `"[e1, e2, ...]"` where each element is converted via `String::from_any<T>(item)`.
- **Complexity:** $O(n)$ iterations using `StringBuilder`.

## Example

```solix
import solix.collections.Collections;
import solix.collections.List;
import solix.core.String;

bool eq = Collections::are_equal<String>(new String("abc"), new String("abc")); // true
int32 cmp = Collections::compare_values<int32>(3, 10);                         // -1
int32 null_cmp = Collections::compare_values<String>(null, new String("a"));   // -1

List<int32> nums = List::of<int32>(1, 2, 3);
String formatted = Collections::to_string<int32>(nums);                        // "[1, 2, 3]"
```
