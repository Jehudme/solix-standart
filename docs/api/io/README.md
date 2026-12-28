# `solix.io`

Console I/O, filesystem paths, directories, files, bundled resources, raw byte streams, and UTF-8 buffered readers/writers.

## Modules

| Module | Public Declarations | Summary |
| :--- | :--- | :--- |
| [`Enums`](Enums.md) | `FileMode`, `SeekOrigin`, `ConsoleColor` | Integer-backed enums for file open modes, stream seek anchors, and ANSI console colors. |
| [`IStream`](IStream.md) | `IStream` | Core raw byte-stream interface implemented by `FileStream` and `MemoryStream`. |
| [`FileStream`](FileStream.md) | `FileStream` | Unbuffered (Solix-layer) OS-file-backed `IStream` with destructor-backed `close()`. |
| [`MemoryStream`](MemoryStream.md) | `MemoryStream` | Growable in-memory `int8[]` `IStream` bounded by 32-bit length/position. |
| [`BufferedReader`](BufferedReader.md) | `BufferedReader` | Prefetch-buffered byte and UTF-8 line reader wrapping an `IStream` (default 4096 bytes). |
| [`StreamReader`](StreamReader.md) | `StreamReader` | UTF-8 text reader over `BufferedReader` adding `read_to_end()`. |
| [`StreamWriter`](StreamWriter.md) | `StreamWriter` | Unbuffered UTF-8 text writer over `IStream` emitting Unix `\n` newlines and flushing on `close()`. |
| [`Console`](Console.md) | `Console` | Static stdout/stderr/stdin helpers, `printf`, colorized diagnostics, and terminal control. |
| [`Path`](Path.md) | `Path` | Lexical path wrapper implementing `IStringable` and `IEquatable<Path>` with `/` joining and `res://` helpers. |
| [`Directory`](Directory.md) | `Directory` | Static directory creation, deletion, listing, and working directory management. |
| [`File`](File.md) | `File` | Static whole-file I/O, metadata, and `mount://` virtual path resolution (`.slxpac` aware). |
| [`Resource`](Resource.md) | `Resource` | Read-only access to bundled application resources under the runtime resource root. |

## Choosing the Right API

- **Whole small files / config assets:** Use [`File`](File.md) (supports `mount://` paths) or [`Resource`](Resource.md) (read-only bundled assets).
- **Large files or streaming text:** Open a [`FileStream`](FileStream.md) and wrap it in [`StreamReader`](StreamReader.md) / [`BufferedReader`](BufferedReader.md) or [`StreamWriter`](StreamWriter.md).
- **Raw binary protocols or in-memory buffers:** Use [`FileStream`](FileStream.md) or [`MemoryStream`](MemoryStream.md) through the [`IStream`](IStream.md) interface.

> [!WARNING]
> `BufferedReader`, `StreamReader`, and `StreamWriter` take closing ownership of the `IStream` they wrap. Always close the outermost wrapper explicitly for deterministic flushing and OS handle release.
