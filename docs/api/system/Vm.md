# `Vm`

> [!NOTE]
> Package: `solix.system` · Source: `src/system/Vm.slx`

## Overview

`Vm` exposes runtime introspection and garbage/cycle-collector controls for the Solix virtual machine. It can read individual numeric counters by metric ID (`0..=59`), populate a full [`VmMetrics`](VmMetrics.md) snapshot, check the active container packaging format, trigger manual cycle collection, and adjust the cycle-collector trigger threshold.

- **Blocking vs. non-blocking:** Metric queries are fast synchronous reads. `collect_cycles()` runs the ARC cycle collector synchronously on the calling thread.
- **Thread safety:** Safe to call from any thread; individual counters returned by `metrics()` are read sequentially via 60 `native_get_metric` calls rather than a single atomic stop-the-world snapshot.
- **Lifecycle / cleanup:** Static utility class; no resources to close.

> [!NOTE]
> Because `Vm::metrics()` performs 60 separate `native_get_metric(0..59)` calls, values across related fields (e.g., `heap_allocated_bytes` vs. `heap_freed_bytes`) may reflect slightly different instants under heavy concurrency.

> [!TIP]
> Use `Vm::get_metric(id)` directly when polling a single counter in a hot path or telemetry loop to avoid allocating a full `VmMetrics` object and making 60 native calls.

## Class `Vm`

```solix
public class Vm
```

### Public Methods

#### `get_metric`

```solix
public static int64 get_metric(int32 metric_id)
```

Reads a single VM telemetry counter by its numeric ID (`0..=59`). See [`VmMetrics`](VmMetrics.md) for the complete ID-to-field table.

- **Parameters:**
  - `metric_id` — Metric index (`0` through `59`).
- **Returns:** Current `int64` value of the metric (or `0` for unrecognized IDs / missing arguments).

#### `metrics`

```solix
public static VmMetrics metrics()
```

Allocates a new [`VmMetrics`](VmMetrics.md) instance and populates all 60 fields (`0..=59`) via `Vm::native_get_metric`.

- **Returns:** A populated `VmMetrics` snapshot.

#### `is_container_slxpac`

```solix
public static bool is_container_slxpac()
```

Returns `true` if VM metric `36` (`container_is_slxpac`) equals `1`. Unlike [`Environment::is_slxpac()`](Environment.md), this does **not** fall back to the `SOLIX_CONTAINER_KIND` environment variable.

#### `is_container_slxarc`

```solix
public static bool is_container_slxarc()
```

Returns `true` if VM metric `37` (`container_is_slxarc`) equals `1`. Does not fall back to `SOLIX_CONTAINER_KIND`.

#### `is_container_slxb`

```solix
public static bool is_container_slxb()
```

Returns `true` if VM metric `38` (`container_is_slxb`) equals `1`.

#### `collect_cycles`

```solix
public static int64 collect_cycles()
```

Runs the ARC cycle collector immediately to reclaim unreachable reference cycles.

- **Returns:** Number of cyclic objects collected (`>= 0`).

#### `set_cycle_threshold`

```solix
public static void set_cycle_threshold(int32 threshold)
```

Configures the threshold controlling how frequently the ARC cycle collector runs automatically.

- **Parameters:**
  - `threshold` — Cycle collector candidate threshold (cast to `u32` in the native bridge).

## Example

```solix
import solix.system.Vm;
import solix.system.VmMetrics;

VmMetrics snap = Vm::metrics();
int64 live_bytes = snap.heap_live_bytes;
int64 heap_cap = Vm::get_metric(56); // heap_capacity_bytes

Vm::set_cycle_threshold(256);
int64 freed_cycles = Vm::collect_cycles();
```
