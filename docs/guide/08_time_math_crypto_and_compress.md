# 08. Time, Math, Crypto, Compression & System

> [!TIP]
> Everything you need for timing, hashing, encoding, compressing payloads, and interacting with the host environment lives in `solix.time`, `solix.math`, `solix.crypto`, `solix.compress`, and `solix.system`.

## 1. Timing & Durations (`solix.time`)

```solix
package guide.time_demo;

import solix.io.Console;
import solix.time.Stopwatch;

public class Main {
    public static int32 main() {
        Stopwatch watch = Stopwatch::start_new();
        Stopwatch::sleep(10L);
        watch.stop();
        Console::println("elapsed_ms=" + watch.elapsed_millis());
        return 0;
    }
}
```

- Use `Stopwatch` and `Instant` for monotonic latency measurements (immune to system clock jumps).
- Use `DateTime` for UTC/local wall-clock timestamps and calendar fields.

## 2. Hashing, Encoding & Compression

```solix
package guide.crypto_demo;

import solix.compress.Gzip;
import solix.crypto.Base64;
import solix.crypto.Hash;
import solix.io.Console;

public class Main {
    public static int32 main() {
        Console::println("sha256=" + Hash::sha256_hex("solix"));
        Console::println("b64=" + Base64::encode_string("solix"));

        int8[] packed = Gzip::compress_string("hello hello hello hello");
        Console::println("gzip_bytes=" + packed.length);
        return 0;
    }
}
```

> [!WARNING]
> Do **not** use `Hash::md5` or `Hash::sha1` for passwords or security-sensitive signatures — use `Hash::sha256` and `Hash::constant_time_equals` for comparing secrets/digests.

## 3. Math & System Utilities

- **`solix.math`:** `Math` scalar/trigonometric/integer helpers and `Random` PRNG.
- **`solix.system`:** `Environment` (env vars, cwd, OS info), `Process` (spawning subprocesses), `Vm` & `VmMetrics` (runtime diagnostics).

See the API References: [time](../api/time/README.md) · [math](../api/math/README.md) · [crypto](../api/crypto/README.md) · [compress](../api/compress/README.md) · [system](../api/system/README.md).
