# `String`

> [!NOTE]
> Package: `solix.core` · Source: `src/core/String.slx`

## Class `String`

```solix
public class String implements IStringable, IHashable, IEquatable<String>, IComparable<String>, ICloneable<String>
```

### Fields

```solix
public string data;
```

### Public Methods & Constructors

```solix
public String();
public String(string text);
public String(String other);
public String(char[] characters);
public String(char[] characters, int32 offset, int32 count);
public String(int32 value);
public String(int64 value);
public String(float64 value);
public String(bool value);
public String(char character);
public int32 length();
public bool is_empty();
public bool is_blank();
public char char_at(int32 index);
public String substring(int32 start_index);
public String substring(int32 start_index, int32 count);
public String slice(int32 start_index, int32 end_index);
public String to_upper();
public String to_lower();
public String trim();
public String trim_start();
public String trim_end();
public bool starts_with(String prefix);
public bool starts_with(string prefix);
public bool ends_with(String suffix);
public bool ends_with(string suffix);
public bool contains(String needle);
public bool contains(string needle);
public int32 index_of(String needle);
public int32 index_of(string needle);
public int32 index_of(String needle, int32 start_index);
public int32 index_of(string needle, int32 start_index);
public int32 index_of(char needle);
public int32 index_of(char needle, int32 start_index);
public int32 last_index_of(char needle);
public int32 last_index_of(String needle);
public int32 last_index_of(string needle);
public int32 count(String needle);
public String replace(String old_token, String new_token);
public String replace(string old_token, string new_token);
public String replace_first(String old_token, String new_token);
public String repeat(int32 repetitions);
public String pad_left(int32 total_width, char pad_char);
public String pad_right(int32 total_width, char pad_char);
public String reverse();
public String[] split(char delimiter);
public String[] lines();
public static String join(String delimiter, String[] elements);
public static String format_array(String format_string, String[] arguments);
public static String format<args...>(string format_string, args... arguments);
public static String format<args...>(String format_string, args... arguments);
public static String from_int32(int32 value);
public static String from_int64(int64 value);
public static String from_float64(float64 value);
public static String from_bool(bool value);
public static String from_any<T>(T value);
public int32 to_int32();
public int64 to_int64();
public float64 to_float64();
public bool to_bool();
public static int32 parse_int(String text);
public static float64 parse_double(String text);
public static bool parse_bool(String text);
public char[] to_chars();
public int8[] to_utf8_bytes();
public static String from_utf8_bytes(int8[] raw_bytes);
public static String from_utf8_bytes(int8[] raw_bytes, int32 offset, int32 count);
public int32 hash_code();
public bool equals(String other);
public int32 compare_to(String other);
public String clone();
public String to_string();
public String operator+(String other);
public String operator+(string other);
public bool operator==(String other);
public bool operator!=(String other);
public bool operator<(String other);
public bool operator<=(String other);
public bool operator>(String other);
public bool operator>=(String other);
```
