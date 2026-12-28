# `StringBuilder`

> [!NOTE]
> Package: `solix.core` · Source: `src/core/StringBuilder.slx`

## Class `StringBuilder`

```solix
public class StringBuilder implements IStringable
```

### Public Methods & Constructors

```solix
public StringBuilder();
public StringBuilder(int32 initial_capacity);
public StringBuilder(String initial_text);
public StringBuilder(string initial_text);
public void ensure_capacity(int32 minimum_capacity);
public StringBuilder append(String text);
public StringBuilder append(string text);
public StringBuilder append(char[] characters);
public StringBuilder append_char(char character);
public StringBuilder append_int(int32 value);
public StringBuilder append_long(int64 value);
public StringBuilder append_double(float64 value);
public StringBuilder append_bool(bool value);
public StringBuilder append_line(String text);
public StringBuilder append_line(string text);
public StringBuilder append_line();
public StringBuilder insert(int32 index, String text);
public StringBuilder insert(int32 index, string text);
public StringBuilder delete_range(int32 start_index, int32 length_to_remove);
public StringBuilder remove(int32 start_index, int32 length_to_remove);
public StringBuilder replace(char old_character, char new_character);
public StringBuilder reverse();
public char char_at(int32 index);
public void set_char_at(int32 index, char character);
public int32 length();
public int32 capacity();
public void clear();
public char[] to_chars();
public String to_string();
```
