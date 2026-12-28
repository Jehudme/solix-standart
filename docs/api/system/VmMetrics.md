# `VmMetrics`

> [!NOTE]
> Package: `solix.system` · Source: `src/system/VmMetrics.slx`

## Overview

`VmMetrics` is a plain data class containing 60 public `int64` telemetry fields populated by [`Vm::metrics()`](Vm.md). Every field corresponds directly to a numeric metric ID (`0..=59`) accepted by [`Vm::get_metric(int32)`](Vm.md).

- **Blocking vs. non-blocking:** Plain in-memory data container.
- **Thread safety:** Mutable public fields with no internal locking; safe to share read-only once returned by `Vm::metrics()`.
- **Lifecycle / cleanup:** Managed by ARC; no resources to release.

> [!NOTE]
> Boolean container flags (`container_is_slxpac`, `container_is_slxarc`, `container_is_slxb`, `container_manifest_present`) are stored as `int64` (`1` for true, `0` for false).

## Class `VmMetrics`

```solix
public class VmMetrics
```

### Public Fields by Metric ID

#### Memory & Heap (`0..=11`)

| ID | Field | Type | Description |
| :--- | :--- | :--- | :--- |
| `0` | `heap_allocated_bytes` | `int64` | Cumulative bytes allocated on the VM heap. |
| `1` | `heap_freed_bytes` | `int64` | Cumulative bytes freed on the VM heap. |
| `2` | `heap_live_bytes` | `int64` | Currently live bytes on the VM heap. |
| `3` | `heap_peak_bytes` | `int64` | Peak live heap bytes observed. |
| `4` | `heap_total_blocks` | `int64` | Cumulative heap blocks allocated. |
| `5` | `heap_live_blocks` | `int64` | Currently live heap blocks. |
| `6` | `heap_string_blocks` | `int64` | Live string allocation blocks. |
| `7` | `heap_array_blocks` | `int64` | Live array allocation blocks. |
| `8` | `heap_object_blocks` | `int64` | Live object allocation blocks. |
| `9` | `heap_closure_blocks` | `int64` | Live closure allocation blocks. |
| `10` | `heap_gc_compact_count` | `int64` | Number of heap compaction events. |
| `11` | `heap_large_allocation_count` | `int64` | Number of large heap allocations. |

#### ARC & Cycle Collector (`12..=19`)

| ID | Field | Type | Description |
| :--- | :--- | :--- | :--- |
| `12` | `arc_incref_count` | `int64` | Total ARC retain (`incref`) operations. |
| `13` | `arc_decref_count` | `int64` | Total ARC release (`decref`) operations. |
| `14` | `arc_free_count` | `int64` | Total objects freed via ARC zero-refcount. |
| `15` | `arc_cycle_collector_runs` | `int64` | Number of cycle-collector invocations. |
| `16` | `arc_cycle_collector_candidates` | `int64` | Current/tracked cycle-collector candidate count. |
| `17` | `arc_cycles_collected` | `int64` | Total cyclic objects reclaimed. |
| `18` | `arc_cycle_collector_time_micros` | `int64` | Cumulative cycle-collector runtime in microseconds. |
| `19` | `arc_elided_ops_count` | `int64` | ARC reference-count operations elided by optimization. |

#### Call Stack (`20..=27`)

| ID | Field | Type | Description |
| :--- | :--- | :--- | :--- |
| `20` | `stack_current_depth` | `int64` | Current call-stack depth. |
| `21` | `stack_max_depth` | `int64` | Maximum call-stack depth observed. |
| `22` | `stack_frame_count` | `int64` | Total stack frame count. |
| `23` | `stack_spill_count` | `int64` | Stack spill count. |
| `24` | `stack_allocated_slots` | `int64` | Allocated stack slot count. |
| `25` | `stack_active_registers` | `int64` | Active register count. |
| `26` | `stack_exception_handlers_active` | `int64` | Active exception handler frames. |
| `27` | `stack_unwind_count` | `int64` | Total stack unwind operations. |

#### Functions & Bytecode Execution (`28..=35`)

| ID | Field | Type | Description |
| :--- | :--- | :--- | :--- |
| `28` | `func_total_registered` | `int64` | Total registered functions. |
| `29` | `func_total_invocations` | `int64` | Total function invocations. |
| `30` | `func_native_invocations` | `int64` | Total native bridge invocations. |
| `31` | `func_inlined_invocations` | `int64` | Total inlined function invocations. |
| `32` | `vm_instructions_executed` | `int64` | Total VM bytecode instructions executed. |
| `33` | `vm_bytecode_version` | `int64` | Active bytecode format version. |
| `34` | `vm_opt_level` | `int64` | Active VM optimization level. |
| `35` | `vm_trap_count` | `int64` | Total VM traps encountered. |

#### Container & Environment Context (`36..=43`)

| ID | Field | Type | Description |
| :--- | :--- | :--- | :--- |
| `36` | `container_is_slxpac` | `int64` | `1` if running from a `.slxpac` container, else `0`. |
| `37` | `container_is_slxarc` | `int64` | `1` if running from a `.slxarc` container, else `0`. |
| `38` | `container_is_slxb` | `int64` | `1` if running from a `.slxb` binary, else `0`. |
| `39` | `container_profile` | `int64` | Numeric container profile identifier. |
| `40` | `container_resource_count` | `int64` | Number of bundled container resources. |
| `41` | `container_resource_total_bytes` | `int64` | Total byte size of bundled container resources. |
| `42` | `container_native_lib_count` | `int64` | Number of bundled native libraries. |
| `43` | `container_manifest_present` | `int64` | `1` if a container manifest is present, else `0`. |

#### Host Process & System (`44..=55`)

| ID | Field | Type | Description |
| :--- | :--- | :--- | :--- |
| `44` | `process_pid` | `int64` | Current OS process ID. |
| `45` | `process_parent_pid` | `int64` | Parent OS process ID. |
| `46` | `process_uptime_millis` | `int64` | Process uptime in milliseconds. |
| `47` | `process_cpu_time_millis` | `int64` | Process CPU time consumed in milliseconds. |
| `48` | `process_memory_rss_bytes` | `int64` | Process resident set size (RSS) in bytes. |
| `49` | `process_memory_vms_bytes` | `int64` | Process virtual memory size (VMS) in bytes. |
| `50` | `process_thread_count` | `int64` | Current process thread count. |
| `51` | `process_open_fd_count` | `int64` | Open file descriptor count. |
| `52` | `sys_available_parallelism` | `int64` | Available logical CPU parallelism. |
| `53` | `sys_page_size_bytes` | `int64` | Host OS memory page size in bytes. |
| `54` | `sys_total_memory_bytes` | `int64` | Total host physical memory in bytes. |
| `55` | `sys_free_memory_bytes` | `int64` | Free host physical memory in bytes. |

#### Heap Capacity & JIT Telemetry (`56..=59`)

| ID | Field | Type | Description |
| :--- | :--- | :--- | :--- |
| `56` | `heap_capacity_bytes` | `int64` | Current VM heap capacity in bytes. |
| `57` | `jit_compiled_functions` | `int64` | Number of functions compiled by the JIT. |
| `58` | `jit_compile_time_micros` | `int64` | Cumulative JIT compilation time in microseconds. |
| `59` | `jit_unsupported_functions` | `int64` | Functions ineligible for JIT compilation. |

## Example

```solix
import solix.system.Vm;
import solix.system.VmMetrics;

VmMetrics m = Vm::metrics();
int64 instructions = m.vm_instructions_executed;
int64 jit_funcs = m.jit_compiled_functions;
int64 rss = m.process_memory_rss_bytes;
```
