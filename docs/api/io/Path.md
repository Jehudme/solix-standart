# `Path`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/Path.slx`

## Class `Path`

```solix
public class Path implements IStringable, IEquatable<Path>
```

### Public Methods & Constructors

```solix
public static char DIRECTORY_SEPARATOR = Path::native_get_separator();
public Path();
public Path(string path_string);
public Path(String path_object);
public Path(char[] characters);
public String value();
public String to_string();
public bool is_empty();
public Path parent();
public Path filename();
public String extension();
public String filename_without_extension();
public bool is_absolute_path();
public bool is_resource();
public Path normalized();
public Path operator/(Path other_path);
public Path operator/(String other_string);
public Path operator/(string other_str);
public bool operator==(Path other_path);
public bool operator!=(Path other_path);
public bool equals(Path other_path);
public static Path join<args...>(args...);
public static String combine(String first_path, String second_path);
public static String combine(string first_path, string second_path);
public static String get_directory_name(String target_path);
public static String get_file_name(String target_path);
public static String get_extension(String target_path);
public static String get_file_name_without_extension(String target_path);
public static bool is_absolute(String target_path);
public static String get_temp_path();
public static String normalize(String target_path);
public static bool is_resource_path(String target_path);
public static String to_resource_path(String relative_path);
```
