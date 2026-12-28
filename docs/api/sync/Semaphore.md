# `Semaphore`

> [!NOTE]
> Package: `solix.sync` · Source: `src/sync/Semaphore.slx`

## Class `Semaphore`

```solix
public class Semaphore
```

### Public Methods & Constructors

```solix
public Semaphore(int32 initial_permits);
public void acquire();
public bool try_acquire();
public bool try_acquire_for(int64 timeout_ms);
public void release();
public void release(int32 count);
public int32 available_permits();
```
