# `FileStream`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/FileStream.slx`

## Class `FileStream`

```solix
public class FileStream implements IStream
```

### Public Methods & Constructors

```solix
public FileStream(string target_path, FileMode mode);
public FileStream(String target_path, FileMode mode);
public FileStream(char[] target_path, FileMode mode);
public int32 read(int8[] buffer, int32 offset, int32 count);
public void write(int8[] buffer, int32 offset, int32 count);
public int32 read_byte();
public void write_byte(int32 value);
public int64 seek(int64 offset, SeekOrigin origin);
public void flush();
public void close();
public int64 length();
public int64 position();
public bool can_read();
public bool can_write();
public bool can_seek();
public bool is_closed();
```
