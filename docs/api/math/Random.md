# `Random`

> [!NOTE]
> Package: `solix.math` · Source: `src/math/Random.slx`

## Class `Random`

```solix
public class Random
```

### Public Methods & Constructors

```solix
public Random();
public Random(int64 seed_value);
public int64 next_int64();
public int32 next_int32();
public int32 next_int32(int32 upper_bound);
public int32 next_int32(int32 lower_bound, int32 upper_bound);
public int32 next_int();
public int32 next_int(int32 upper_bound);
public int32 next_int(int32 lower_bound, int32 upper_bound);
public float64 next_float64();
public float64 next_double();
public bool next_bool();
public void next_bytes(int8[] target_buffer);
```
