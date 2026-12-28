# `BitSet`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/BitSet.slx`

## Class `BitSet`

```solix
public class BitSet implements IStringable
```

### Public Methods & Constructors

```solix
public BitSet();
public BitSet(int32 initial_bit_count);
public int32 size();
public int32 length();
public bool is_empty();
public int32 cardinality();
public bool get(int32 bit_index);
public void set(int32 bit_index);
public void set_value(int32 bit_index, bool bit_value);
public void clear(int32 bit_index);
public void clear_all();
public void flip(int32 bit_index);
public void and_with(BitSet other_bitset);
public void and(BitSet other_bitset);
public void or_with(BitSet other_bitset);
public void or(BitSet other_bitset);
public void xor_with(BitSet other_bitset);
public void xor(BitSet other_bitset);
public void and_not(BitSet other_bitset);
public int32 next_set_bit(int32 from_index);
public int32 next_clear_bit(int32 from_index);
public String to_string();
```
