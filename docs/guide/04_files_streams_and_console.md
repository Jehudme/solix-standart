# 04. Files, Streams & Console I/O

> [!TIP]
> Use `File` for one-shot reads/writes, `Path` for portable path joining, and `FileStream` / `BufferedReader` / `StreamReader` / `StreamWriter` for large or incremental files.

## 1. Quick File & Path Operations

```solix
package guide.io_demo;

import solix.io.Console;
import solix.io.File;
import solix.io.Path;

public class Main {
    public static int32 main() {
        string target = Path::join("tmp_demo", "notes.txt");
        if (File::exists(target)) {
            Console::println("found: " + target);
        } else {
            Console::println("missing: " + target);
        }
        return 0;
    }
}
```

## 2. Console Output & Streams

- **`Console`** writes standard output, errors, and formatted text (`Console::println`, `Console::error`, etc.).
- **`FileStream` & `MemoryStream`** implement `IStream` for raw byte reads, writes, and seeking.
- **`BufferedReader`, `StreamReader`, `StreamWriter`** layer line-oriented and buffered text I/O over streams.
- **`Directory`** handles folder creation, listing, and deletion.
- **`Resource`** loads packaged assets bundled under a `.slxp` container's `resources/` directory.

> [!WARNING]
> Always close stream handles when finished so file descriptors are released promptly and buffered writes are flushed to disk.

See the complete [I/O API Reference](../api/io/README.md) for every method, mode enum, and error behavior.
