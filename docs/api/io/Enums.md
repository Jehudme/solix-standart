# `Enums`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/Enums.slx`

## Overview

`Enums` defines the core integer-backed enumerations shared across `solix.io`:

- [`FileMode`](Enums.md#enum-filemode) controls how [`FileStream`](FileStream.md) opens an OS file handle (read-only, truncate/write, append, or read/write).
- [`SeekOrigin`](Enums.md#enum-seekorigin) anchors relative byte offsets passed to [`IStream.seek`](IStream.md#seekint64-offset-seekorigin-origin) on [`FileStream`](FileStream.md) and [`MemoryStream`](MemoryStream.md).
- [`ConsoleColor`](Enums.md#enum-consolecolor) selects standard ANSI foreground colors in [`Console.set_color`](Console.md#set_colorconsolecolor-color).

These enums are plain value tags with no owned resources, buffering, or close semantics. At runtime, callers cast them directly to `int32` before passing them to native bindings (`(int32)mode`, `(int32)origin`, `(int32)color`), so their explicit numeric values match the runtime ABI.

---

## Enum `FileMode`

```solix
public enum FileMode {
    READ = 0,
    WRITE = 1,
    APPEND = 2,
    READ_WRITE = 3,
}
```

Specifies access and open mode for [`FileStream`](FileStream.md). `FileStream` operates on raw bytes in all modes; text encoding is handled by higher-level wrappers such as [`StreamReader`](StreamReader.md) and [`StreamWriter`](StreamWriter.md).

| Variant | Value | `can_read()` | `can_write()` | Behavior |
| :--- | :---: | :---: | :---: | :--- |
| `FileMode.READ` | `0` | `true` | `false` | Opens an existing file for reading. [`FileStream`](FileStream.md) throws `FileNotFoundException` if opening fails. |
| `FileMode.WRITE` | `1` | `false` | `true` | Opens a file for writing. Throws `IOException` if opening fails. |
| `FileMode.APPEND` | `2` | `false` | `true` | Opens a file for appending bytes. Throws `IOException` if opening fails. |
| `FileMode.READ_WRITE` | `3` | `true` | `true` | Opens a file for both reading and writing. Throws `IOException` if opening fails. |

> [!TIP]
> When opening a file solely to read, prefer `FileMode.READ` so missing files surface specifically as `FileNotFoundException` rather than a generic `IOException`.

> [!WARNING]
> `FileStream` checks `can_read()` and `can_write()` based strictly on the `FileMode` supplied at construction (plus `closed_flag`). Check those flags before performing I/O when accepting an arbitrary `IStream`.

---

## Enum `SeekOrigin`

```solix
public enum SeekOrigin {
    BEGIN = 0,
    CURRENT = 1,
    END = 2,
}
```

Defines the reference point for byte-offset positioning in `seek(offset, origin)`.

| Variant | Value | Reference Position |
| :--- | :---: | :--- |
| `SeekOrigin.BEGIN` | `0` | Beginning of the stream (byte offset `0`). |
| `SeekOrigin.CURRENT` | `1` | Current stream cursor position (`position()`). |
| `SeekOrigin.END` | `2` | End of the stream (`length()`). |

> [!NOTE]
> On [`MemoryStream`](MemoryStream.md), seeking to a position past `length()` is permitted (up to `2147483647L`). Subsequent reads return `0` / `-1` until a write extends the stream length. Negative resulting positions throw `ArgumentOutOfRangeException`.

---

## Enum `ConsoleColor`

```solix
public enum ConsoleColor {
    BLACK = 0,
    RED = 1,
    GREEN = 2,
    YELLOW = 3,
    BLUE = 4,
    MAGENTA = 5,
    CYAN = 6,
    WHITE = 7,
    RESET = 8,
}
```

Selects terminal color output via [`Console.set_color`](Console.md#set_colorconsolecolor-color).

| Variant | Value | Description |
| :--- | :---: | :--- |
| `ConsoleColor.BLACK` | `0` | Black text. |
| `ConsoleColor.RED` | `1` | Red text. |
| `ConsoleColor.GREEN` | `2` | Green text. |
| `ConsoleColor.YELLOW` | `3` | Yellow text. |
| `ConsoleColor.BLUE` | `4` | Blue text. |
| `ConsoleColor.MAGENTA` | `5` | Magenta text. |
| `ConsoleColor.CYAN` | `6` | Cyan text. |
| `ConsoleColor.WHITE` | `7` | White text. |
| `ConsoleColor.RESET` | `8` | Resets terminal color attributes to default (equivalent intent to [`Console.reset_color()`](Console.md#reset_color)). |

> [!TIP]
> Always follow `Console::set_color(...)` with `Console::reset_color()` (or `ConsoleColor.RESET`)—especially before returning or inside error handlers—so terminal colors do not bleed into subsequent output.

---

## Usage Example

```solix
import solix.io.FileStream;
import solix.io.FileMode;
import solix.io.SeekOrigin;
import solix.io.Console;
import solix.io.ConsoleColor;

FileStream fs = new FileStream("data.bin", FileMode.READ_WRITE);
fs.seek(0L, SeekOrigin.END);
fs.write_byte(0x41);
fs.close();

Console::set_color(ConsoleColor.GREEN);
Console::println("Appended 1 byte.");
Console::reset_color();
```
