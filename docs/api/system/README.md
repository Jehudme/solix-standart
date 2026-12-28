# `solix.system`

Process environment, operating system introspection, child subprocess execution, console alias, and VM runtime telemetry.

## Modules

| Module | Public Declarations | Description |
| :--- | :--- | :--- |
| [`Console`](Console.md) | `Console` (alias) | Re-export alias for [`solix.io.Console`](../io/Console.md). |
| [`Environment`](Environment.md) | `Environment` | Environment variables (virtual override layer), OS/CPU/PID info, directories, container detection, and `exit_process`. |
| [`Process`](Process.md) | `Process` | Spawns and manages external child processes with piped stdout/stderr capture and RAII kill cleanup. |
| [`ProcessResult`](ProcessResult.md) | `ProcessResult` | Immutable-style result container holding `exit_code`, `standard_output`, and `standard_error`. |
| [`Vm`](Vm.md) | `Vm` | Queries VM metrics (`0..=59`), inspects container mode, triggers cycle collection, and tunes cycle threshold. |
| [`VmMetrics`](VmMetrics.md) | `VmMetrics` | Snapshot struct of all 60 VM, heap, ARC, stack, container, process, system, and JIT counters. |

> [!NOTE]
> `Environment::set_env` stores overrides in a process-local virtual map rather than calling OS `setenv`. Those overrides are visible to `Environment::get_env`, `Environment::get_all_env`, and child processes started via [`Process`](Process.md).
