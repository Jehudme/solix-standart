# `MemoryStream`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/MemoryStream.slx`

## Class `MemoryStream`

```solix
public class MemoryStream implements IStream
```

### Public Methods & Constructors

```solix
public MemoryStream();
public MemoryStream(int32 initial_capacity);
public MemoryStream(int8[] initial_buffer);
public int32 read(int8[] destination_buffer, int32 target_offset, int32 bytes_to_read);
public void write(int8[] source_buffer, int32 source_offset, int32 bytes_to_write);
public int32 read_byte();
public void write_byte(int32 byte_value);
public int64 seek(int64 byte_offset, SeekOrigin seek_origin);
public void flush();
public void close();
public int64 length();
public int64 position();
public int8[] to_array();
public bool can_read();
public bool can_write();
public bool can_seek();
```
