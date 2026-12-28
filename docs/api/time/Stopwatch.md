# `Stopwatch`

> [!NOTE]
> Package: `solix.time` · Source: `src/time/Stopwatch.slx`

## Class `Stopwatch`

```solix
public class Stopwatch
```

### Public Methods & Constructors

```solix
public Stopwatch();
public static Stopwatch start_new();
public void start();
public void stop();
public void reset();
public void restart();
public bool is_running();
public Duration elapsed();
public int64 elapsed_nanos();
public int64 elapsed_millis();
public static void sleep(int64 milliseconds);
```
