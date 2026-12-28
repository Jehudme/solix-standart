# `ThreadPool`

> [!NOTE]
> Package: `solix.sync` · Source: `src/sync/ThreadPool.slx`

## Class `PoolTask`

```solix
public class PoolTask
```

### Public Methods & Constructors

```solix
public void(*)() callback;
public PoolTask(void(*)() callback);
```

## Class `ThreadPoolState`

```solix
public class ThreadPoolState
```

### Fields

```solix
public Queue<PoolTask> tasks;
public bool shutdown_requested;
public bool stop_immediately;
public int32 active_workers;
```

### Public Methods & Constructors

```solix
public ThreadPoolState(int32 worker_count);
```

## Class `ThreadPool`

```solix
public class ThreadPool
```

### Public Methods & Constructors

```solix
public ThreadPool();
public ThreadPool(int32 num_workers);
public void set_on_task_error(void(*)(string) handler);
public void submit(void(*)() task);
public void shutdown();
public void shutdown_now();
public void await_termination();
public bool await_termination(int64 timeout_ms);
public bool is_shutdown();
public bool is_terminated();
```
