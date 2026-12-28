# `BitSet`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/BitSet.slx`

## Overview

`BitSet` is a dynamically growing vector of boolean flags packed into a contiguous `int64[]` array (64 bits per word). It uses `Primitives::bit_count64`, `count_leading_zeros64`, and `count_trailing_zeros64` for fast hardware-friendly population counts and bit scanning.

### Complexity

| Operation | Time | Space | Notes |
| :--- | :--- | :--- | :--- |
| `size` | $O(1)$ | $O(1)$ | Allocated capacity in bits (`words.length * 64`) |
| `get`, `clear(bit_index)` | $O(1)$ | $O(1)$ | Never grows the backing array |
| `set`, `set_value`, `flip` | $O(1)$ amortized / $O(w)$ on resize | $O(1)$ amortized | Doubles word count when growing |
| `length`, `cardinality`, `is_empty`, `clear_all` | $O(w)$ | $O(1)$ | Where $w = \text{words.length}$ |
| `and_with`, `and`, `or_with`, `or`, `xor_with`, `xor`, `and_not` | $O(w)$ | $O(1)$ (or resize for `or`/`xor`) | In-place word-by-word bitwise operations |
| `next_set_bit`, `next_clear_bit` | $O(w)$ worst | $O(1)$ | Scans forward using `count_trailing_zeros64` |
| `to_string` | $O(w + k)$ | $O(k)$ | $k$ = number of set bits |

**When to choose `BitSet` over siblings:**
- Use `BitSet` for dense sets of non-negative integer indices (flags, graph visited masks, bloom filters, prime sieves, permission masks) — it uses **1 bit per element** instead of boxed/hash-table entries.
- Use [`HashSet<int32>`](HashSet.md) or [`TreeSet<int32>`](TreeSet.md) for sparse or negative integer keys.

> [!NOTE]
> `BitSet` implements only `IStringable`. It does not implement `ICollection`, `IIterable`, or `ISet`. Iterate set bits using `next_set_bit(0)` in a loop.

---

## Class `BitSet`

```solix
public class BitSet implements IStringable
```

### Constructors

#### `BitSet()`
```solix
public BitSet()
```
Allocates 1 word (64 bits) initialized to all zeros.

#### `BitSet(int32 initial_bit_count)`
```solix
public BitSet(int32 initial_bit_count)
```
Allocates `max(1, ceil(initial_bit_count / 64))` zero-initialized 64-bit words.
- **Throws:** `IllegalArgumentException` if `initial_bit_count < 0`.

### Sizing & Inspection Methods

#### `size()`
```solix
public int32 size()
```
Returns the total **allocated bit capacity** (`storage_words.length * 64`). This is *not* the number of set bits (use `cardinality()`) and *not* the logical length (use `length()`).

> [!WARNING]
> Internal word growth caps at `1073741824` words, while `size()` and bit indices are `int32`. Allocating more than `33554431` words ($2^{31}$ bits) overflows `int32` bit indices and `size()`.

#### `length()`
```solix
public int32 length()
```
Returns the **logical size**: one plus the index of the highest set bit, or `0` if no bits are set. Uses `Primitives::count_leading_zeros64`.

#### `cardinality()`
```solix
public int32 cardinality()
```
Returns the total number of bits currently set to `true` across all words using `Primitives::bit_count64`.

#### `is_empty()`
```solix
public bool is_empty()
```
Returns `true` if no bits are set (`cardinality() == 0`).

> [!NOTE]
> `is_empty()` calls `cardinality()`, so it scans every allocated word ($O(w)$) rather than short-circuiting on the first non-zero word.

### Single-Bit Operations

#### `get(int32 bit_index)`
```solix
public bool get(int32 bit_index)
```
Returns the value of the bit at `bit_index`. Returns `false` if `bit_index` is beyond the currently allocated capacity (does **not** resize).
- **Throws:** `IndexOutOfBoundsException("Bit index cannot be negative")` if `bit_index < 0`.

#### `set(int32 bit_index)`
```solix
public void set(int32 bit_index)
```
Sets the bit at `bit_index` to `true`, growing the backing array (doubling capacity, or jumping to the required word count) if needed.
- **Throws:** `IndexOutOfBoundsException` if `bit_index < 0`; `IllegalArgumentException` on capacity overflow.

#### `set_value(int32 bit_index, bool bit_value)`
```solix
public void set_value(int32 bit_index, bool bit_value)
```
Calls `set(bit_index)` if `bit_value` is `true`, or `clear(bit_index)` if `false`.
- **Throws:** `IndexOutOfBoundsException` if `bit_index < 0`.

#### `clear(int32 bit_index)`
```solix
public void clear(int32 bit_index)
```
Clears the bit at `bit_index` to `false`. Does nothing if `bit_index` is beyond allocated capacity (does **not** grow or shrink).
- **Throws:** `IndexOutOfBoundsException` if `bit_index < 0`.

#### `clear_all()`
```solix
public void clear_all()
```
Resets all allocated words to `0L` without shrinking capacity.

#### `flip(int32 bit_index)`
```solix
public void flip(int32 bit_index)
```
Toggles the bit at `bit_index` (growing the backing array if `bit_index` exceeds current capacity).
- **Throws:** `IndexOutOfBoundsException` if `bit_index < 0`; `IllegalArgumentException` on capacity overflow.

### Bitwise Set Operations (In-Place)

All bitwise methods mutate `this` in place and throw `IllegalArgumentException` if `other_bitset == null`.

#### `and_with(BitSet other_bitset)` / `and(BitSet other_bitset)`
```solix
public void and_with(BitSet other_bitset)
public void and(BitSet other_bitset)
```
Performs in-place bitwise AND (`this &= other_bitset`). Any words in `this` beyond `other_bitset`'s allocated length are cleared to `0L`. Does not shrink. `and` is an alias for `and_with`.

#### `or_with(BitSet other_bitset)` / `or(BitSet other_bitset)`
```solix
public void or_with(BitSet other_bitset)
public void or(BitSet other_bitset)
```
Performs in-place bitwise OR (`this |= other_bitset`). Grows `this` if `other_bitset` has more allocated words. `or` is an alias for `or_with`.

#### `xor_with(BitSet other_bitset)` / `xor(BitSet other_bitset)`
```solix
public void xor_with(BitSet other_bitset)
public void xor(BitSet other_bitset)
```
Performs in-place bitwise XOR (`this ^= other_bitset`). Grows `this` if `other_bitset` has more allocated words. `xor` is an alias for `xor_with`.

#### `and_not(BitSet other_bitset)`
```solix
public void and_not(BitSet other_bitset)
```
Clears every bit in `this` that is set in `other_bitset` (`this &= ~other_bitset`). Words beyond `other_bitset`'s length are left untouched.

### Bit Scanning & Formatting

#### `next_set_bit(int32 from_index)`
```solix
public int32 next_set_bit(int32 from_index)
```
Returns the smallest index `>= from_index` whose bit is `true`, or `-1` if no such bit exists (including when `from_index` is beyond allocated words).
- **Throws:** `IndexOutOfBoundsException` if `from_index < 0`.

#### `next_clear_bit(int32 from_index)`
```solix
public int32 next_clear_bit(int32 from_index)
```
Returns the smallest index `>= from_index` whose bit is `false`.
- Returns `from_index` immediately if `from_index` is beyond allocated words.
- Returns `storage_words.length * 64` if all remaining allocated bits from `from_index` upward are set.
- **Throws:** `IndexOutOfBoundsException` if `from_index < 0`.

#### `to_string()`
```solix
public String to_string()
```
Returns a set-formatted string of set bit indices in ascending order, e.g. `"{0, 3, 7}"`, or `"{}"` when empty.

## Example

```solix
import solix.collections.BitSet;

BitSet flags = new BitSet(128);
flags.set(3);
flags.set(7);
flags.set(65);

int32 count = flags.cardinality(); // 3
int32 len = flags.length();        // 66

for (int32 bit = flags.next_set_bit(0); bit >= 0; bit = flags.next_set_bit(bit + 1)) {
    // visits 3, 7, 65
}
```
