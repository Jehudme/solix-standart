# `Directory`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/Directory.slx`

## Class `Directory`

```solix
public class Directory
```

### Public Methods & Constructors

```solix
public static bool exists(string directory_path);
public static bool exists(String directory_path);
public static void create_directory(string directory_path);
public static void create_directory(String directory_path);
public static void delete(string directory_path);
public static void delete(String directory_path);
public static void delete_with_recursive(String directory_path, bool recursive);
public static List<String> list_files(string directory_path);
public static List<String> list_files(String directory_path);
public static List<String> list_directories(string directory_path);
public static List<String> list_directories(String directory_path);
public static String get_current_directory();
public static void set_current_directory(string directory_path);
public static void set_current_directory(String directory_path);
```
