# `File`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/File.slx`

## Class `File`

```solix
public class File
```

### Public Methods & Constructors

```solix
public static bool is_mount_path(String file_path);
public static String resolve_mount_path(String file_path, bool is_write_operation);
public static bool exists(string file_path);
public static bool exists(String file_path);
public static bool exists(String file_path, bool is_resource);
public static String read_all_text(string file_path);
public static String read_all_text(String file_path);
public static String read_all_text(String file_path, bool is_resource);
public static int8[] read_all_bytes(string file_path);
public static int8[] read_all_bytes(String file_path);
public static void write_all_text(string file_path, string file_contents);
public static void write_all_text(String file_path, String file_contents);
public static void append_all_text(string file_path, string file_contents);
public static void append_all_text(String file_path, String file_contents);
public static List<String> read_all_lines(string file_path);
public static List<String> read_all_lines(String file_path);
public static List<String> read_all_lines(String file_path, bool is_resource);
public static void delete(string file_path);
public static void delete(String file_path);
public static void copy(string source_path, string destination_path);
public static void copy(String source_path, String destination_path);
public static void move(string source_path, string destination_path);
public static void move(String source_path, String destination_path);
public static int64 get_size(string file_path);
public static int64 get_size(String file_path);
public static int64 get_last_modified_time(string file_path);
public static int64 get_last_modified_time(String file_path);
```
