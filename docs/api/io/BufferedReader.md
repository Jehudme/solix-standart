# `BufferedReader`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/BufferedReader.slx`

## Class `BufferedReader`

```solix
public class BufferedReader
```

### Public Methods & Constructors

```solix
public BufferedReader(IStream stream);
public BufferedReader(IStream stream, int32 buffer_size);
public int32 read();
public String read_line();
public void close();
```
