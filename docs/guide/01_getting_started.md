# 01. Getting Started

> [!TIP]
> Add `solix-standart` to your project's `manifest.yaml` and you get collections, file I/O, JSON, networking, concurrency, time, math, crypto, and compression in one package.

## 1. Add the Dependency

Declare `solix` inside the `dependencies:` block of each profile in `manifest.yaml`:

```yaml
configuration:
  name: my_app
  version: "0.1.0"
  license: Apache-2.0

profiles:
  release:
    entrypoint: Main::main
    sources:
      - src
    platforms:
      - universal
    dependencies:
      solix:
        version: "4.0.2"
        profile: release
        github: "Jehudme/solix-standart"
```

> [!NOTE]
> Use `visibility: private` when writing a library whose public signatures do not expose `solix-standart` types, or `visibility: public` when downstream users need direct access to `solix.*` types.

## 2. Your First Program

```solix
package my_app;

import solix.core.StringBuilder;
import solix.io.Console;

public class Main {
    public static int32 main() {
        StringBuilder message = new StringBuilder();
        message.append("Hello, ");
        message.append("Solix!");
        Console::println(message.to_string());
        return 0;
    }
}
```

```bash
solix build --profile release
solix run --profile release
```

**Expected Output:**
```text
Hello, Solix!
```

## 3. Primitive `string` vs Boxed `solix.core.String`

- Use primitive `string` for literals, lightweight parameters, and simple concatenation.
- Use `solix.core.String` when passing text to generic APIs that expect a class reference (for example `LinkedList<String>`), or when calling rich string helpers.
- Use `StringBuilder` whenever constructing text inside a loop to avoid repeated heap allocations (warning `W0300`).

> [!TIP]
> Continue to [02. Working with Collections](02_collections.md) or jump straight to the [API Reference](../api/README.md).
