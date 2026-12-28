# `Algorithms`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/Algorithms.slx`

## Overview

`Algorithms` is a static utility class providing in-place manipulation, sorting, searching, comparison, and shuffling routines for [`List<T>`](List.md). Specialized overloads avoid generic comparator overhead for `int32`, `int64`, and `float64`.

### Complexity Summary

| Operation | Time (Average) | Time (Worst) | Extra Space | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `reverse`, `fill`, `copy`, `min`, `max`, `equals`, `is_sorted`, `shuffle` | $O(n)$ | $O(n)$ | $O(1)$ | Single linear pass |
| `swap` | $O(1)$ | $O(1)$ | $O(1)$ | Two reads, two writes |
| `sort_int32`, `sort_int64`, `sort_float64`, `sort<T>` | $O(n \log n)$ | $O(n^2)$ | $O(\log n)$ avg / $O(n)$ worst | In-place Lomuto QuickSort with middle-element pivot; **unstable** |
| `binary_search_int32`, `binary_search_int64`, `binary_search<T>` | $O(\log n)$ | $O(\log n)$ | $O(1)$ | Requires list sorted in ascending order |

> [!WARNING]
> All `sort*` methods use **Lomuto partitioning** with the middle element as pivot (`low + (high - low) / 2`). Equal elements are placed on one side (`<=`), so inputs with many duplicate values or adversarial pivot order can degrade to $O(n^2)$ time and $O(n)$ recursion stack depth. The sort is also **unstable** (equal elements may be reordered).

> [!TIP]
> For `List<T>` with a custom comparator, you can also call the convenience method [`list.sort(comparator)`](List.md#sortint32t-t-comparator), which delegates directly to `Algorithms::sort<T>(this, comparator)`.

---

## Class `Algorithms`

```solix
public class Algorithms
```

Static utility class holding one private static PRNG state field (`shuffle_state = 2463534242L`).

### List Manipulation Methods

#### `reverse<T>(List<T> list)`
```solix
public static void reverse<T>(List<T> list)
```
Reverses the elements of `list` in place using two converging indices.
- **Null/empty handling:** No-op if `list == null` or `list.size() <= 1`.
- **Complexity:** $O(n)$ time, $O(1)$ space.

#### `swap<T>(List<T> list, int32 first_index, int32 second_index)`
```solix
public static void swap<T>(List<T> list, int32 first_index, int32 second_index)
```
Swaps the elements at `first_index` and `second_index` in `list`.
- **Null handling:** No-op if `list == null`.
- **Throws:** `IndexOutOfBoundsException` if either index is outside `[0, list.size() - 1]` (propagated from `List.get`/`set`).
- **Complexity:** $O(1)$.

#### `fill<T>(List<T> list, T value)`
```solix
public static void fill<T>(List<T> list, T value)
```
Overwrites every existing element in `list` (`0` through `list.size() - 1`) with `value`. Does not change `list.size()`.
- **Null handling:** No-op if `list == null`.
- **Complexity:** $O(n)$ time, $O(1)$ space.

#### `copy<T>(List<T> source, List<T> destination)`
```solix
public static void copy<T>(List<T> source, List<T> destination)
```
Copies the first `min(source.size(), destination.size())` elements from `source` into existing slots of `destination` via `destination.set(...)`.
- **Null handling:** No-op if either `source` or `destination` is `null`.
- **Complexity:** $O(\min(|source|, |destination|))$.

> [!WARNING]
> `copy` does **not** resize or append to `destination`. If `destination` is empty, nothing is copied. If `source` is longer than `destination`, trailing elements are silently truncated.

### Sorting Methods

#### `sort_int32(List<int32> list)`
```solix
public static void sort_int32(List<int32> list)
```
Sorts a `List<int32>` in ascending order in place using QuickSort.
- **Null/small handling:** No-op if `list == null || list.size() <= 1`.
- **Complexity:** $O(n \log n)$ average, $O(n^2)$ worst case.

#### `sort_int64(List<int64> list)`
```solix
public static void sort_int64(List<int64> list)
```
Sorts a `List<int64>` in ascending order in place using QuickSort.
- **Null/small handling:** No-op if `list == null || list.size() <= 1`.
- **Complexity:** $O(n \log n)$ average, $O(n^2)$ worst case.

#### `sort_float64(List<float64> list)`
```solix
public static void sort_float64(List<float64> list)
```
Sorts a `List<float64>` in ascending order in place using QuickSort.
- **Null/small handling:** No-op if `list == null || list.size() <= 1`.
- **Complexity:** $O(n \log n)$ average, $O(n^2)$ worst case.

> [!WARNING]
> `sort_float64` compares elements with `<=`. Values containing `NaN` break strict weak ordering and can yield improperly sorted results. Filter or handle `NaN` before sorting.

#### `sort<T>(List<T> list, int32(*)(T, T) comparator)`
```solix
public static void sort<T>(List<T> list, int32(*)(T, T) comparator)
```
Sorts `list` in place according to `comparator`. The comparator must define a consistent weak ordering returning `< 0` if the first argument precedes the second, `0` if equivalent, or `> 0` otherwise.
- **Null/small handling:** Validates `comparator` first; if `list == null || list.size() <= 1`, returns immediately after the null check.
- **Throws:** `ArgumentNullException` if `comparator == null` (even when `list == null` or empty).
- **Complexity:** $O(n \log n)$ average, $O(n^2)$ worst case.

### Searching Methods

#### `binary_search_int32(List<int32> list, int32 target_value)`
```solix
public static int32 binary_search_int32(List<int32> list, int32 target_value)
```
Searches an ascending-sorted `List<int32>` for `target_value`.
- **Returns:** Zero-based index of a matching element, or `-1` if `list == null` or `target_value` is not present. If duplicates exist, any matching index may be returned.
- **Complexity:** $O(\log n)$ time, $O(1)$ space.

#### `binary_search_int64(List<int64> list, int64 target_value)`
```solix
public static int32 binary_search_int64(List<int64> list, int64 target_value)
```
Searches an ascending-sorted `List<int64>` for `target_value`.
- **Returns:** Zero-based index of a matching element, or `-1` if `list == null` or not found.
- **Complexity:** $O(\log n)$ time, $O(1)$ space.

#### `binary_search<T>(List<T> list, T target_value, int32(*)(T, T) comparator)`
```solix
public static int32 binary_search<T>(List<T> list, T target_value, int32(*)(T, T) comparator)
```
Searches a list sorted in ascending order according to `comparator` for `target_value`. The midpoint is computed safely as `low + (high - low) / 2` to avoid overflow.
- **Returns:** Index of a matching element, or `-1` if `list == null` or not found.
- **Throws:** `ArgumentNullException` if `comparator == null`.
- **Complexity:** $O(\log n)$ time, $O(1)$ space.

### Inspection & Utility Methods

#### `min<T>(List<T> list, int32(*)(T, T) comparator)`
```solix
public static T min<T>(List<T> list, int32(*)(T, T) comparator)
```
Scans `list` and returns the smallest element according to `comparator`. If multiple elements compare equal to the minimum, the earliest occurrence is returned.
- **Empty/null handling:** Returns `default(T)` if `list == null || list.size() == 0` (does **not** throw).
- **Throws:** `ArgumentNullException` if `comparator == null`.
- **Complexity:** $O(n)$ time, $O(1)$ space.

#### `max<T>(List<T> list, int32(*)(T, T) comparator)`
```solix
public static T max<T>(List<T> list, int32(*)(T, T) comparator)
```
Scans `list` and returns the largest element according to `comparator`. Ties preserve the earliest occurrence.
- **Empty/null handling:** Returns `default(T)` if `list == null || list.size() == 0` (does **not** throw).
- **Throws:** `ArgumentNullException` if `comparator == null`.
- **Complexity:** $O(n)$ time, $O(1)$ space.

#### `equals<T>(List<T> first_list, List<T> second_list, bool(*)(T, T) equality_checker)`
```solix
public static bool equals<T>(List<T> first_list, List<T> second_list, bool(*)(T, T) equality_checker)
```
Checks element-by-element equality between two lists using `equality_checker`.
- **Null handling:** Returns `true` if both lists are `null`; returns `false` if only one is `null` or their sizes differ.
- **Throws:** `ArgumentNullException` if `equality_checker == null`.
- **Complexity:** $O(n)$ time, $O(1)$ space (short-circuits on size mismatch or first difference).

#### `is_sorted<T>(List<T> list, int32(*)(T, T) comparator)`
```solix
public static bool is_sorted<T>(List<T> list, int32(*)(T, T) comparator)
```
Returns `true` if every adjacent pair satisfies `comparator(list.get(i - 1), list.get(i)) <= 0` (non-decreasing order).
- **Null/small handling:** Returns `true` if `list == null || list.size() <= 1`.
- **Throws:** `ArgumentNullException` if `comparator == null`.
- **Complexity:** $O(n)$ time, $O(1)$ space.

#### `shuffle<T>(List<T> list)`
```solix
public static void shuffle<T>(List<T> list)
```
Randomly permutes `list` in place using the Fisher–Yates algorithm driven by an internal 64-bit linear congruential generator (`state = state * 6364136223846793005L + 1442695040888963407L`).
- **Null/small handling:** No-op if `list == null || list.size() <= 1`.
- **Complexity:** $O(n)$ time, $O(1)$ space.

> [!WARNING]
> `shuffle` uses a **fixed initial seed** (`2463534242L`) stored in a global mutable static field without synchronization. It produces the same sequence on every fresh program run, is **not cryptographically secure**, is **not thread-safe**, and has slight modulo bias from `% (current_index + 1)`. For security-sensitive or seeded randomness, shuffle using `solix.math.Random`.

## Example

```solix
import solix.collections.Algorithms;
import solix.collections.List;

List<int32> values = List::of<int32>(42, 7, 19, 3, 25);
Algorithms::sort_int32(values);                       // [3, 7, 19, 25, 42]
int32 idx = Algorithms::binary_search_int32(values, 19); // 2

Algorithms::reverse<int32>(values);                   // [42, 25, 19, 7, 3]
Algorithms::shuffle<int32>(values);                   // deterministic LCG permutation
```
