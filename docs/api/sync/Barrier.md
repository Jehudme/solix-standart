# `Barrier`

> [!NOTE]
> Package: `solix.sync` · Source: `src/sync/Barrier.slx`

## Class `BarrierState`

```solix
public class BarrierState
```

### Fields

```solix
public int32 remaining;
public int32 generation;
```

### Public Methods & Constructors

```solix
public BarrierState(int32 party_count);
```

## Class `Barrier`

```solix
public class Barrier
```

### Public Methods & Constructors

```solix
public Barrier(int32 party_count);
public int32 wait();
```
