# 01. Getting Started

> [!TIP]
> Add `solix-standart` under `profiles.<name>.dependencies:` in your `manifest.yaml`.

## Installation

```yaml
profiles:
  release:
    dependencies:
      solix:
        version: "4.0.2"
        profile: release
        github: "Jehudme/solix-standart"
```

## Hello World & Collections Example

```solix
package demo;

import solix.collections.List;
import solix.collections.HashMap;
import solix.io.Console;

public class Main {
    public static int32 main() {
        List<string> items = new List<string>();
        items.add("alpha");
        items.add("beta");

        HashMap<string, int32> scores = new HashMap<string, int32>();
        scores.put("Ada", 95);

        Console::println("items=" + items.size() + " ada=" + scores.get("Ada"));
        return 0;
    }
}
```
