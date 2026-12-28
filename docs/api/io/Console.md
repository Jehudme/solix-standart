# `Console`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/Console.slx`

## Class `Console`

```solix
public class Console
```

### Public Methods & Constructors

```solix
public static void print(string text);
public static void print(String text);
public static void print(char[] text);
public static void print(int32 value);
public static void print(int64 value);
public static void print(float64 value);
public static void print(bool value);
public static void print(char character);
public static void print(IStringable item);
public static void println();
public static void println(string text);
public static void println(String text);
public static void println(char[] text);
public static void println(int32 value);
public static void println(int64 value);
public static void println(float64 value);
public static void println(bool value);
public static void println(char character);
public static void println(IStringable item);
public static void printf<args...>(string format_template, args...);
public static void printf<args...>(String format_template, args...);
public static void error(string message);
public static void error(String message);
public static void warning(string message);
public static void warning(String message);
public static void info(string message);
public static void info(String message);
public static void success(string message);
public static void success(String message);
public static String read_line();
public static char read_char();
public static int32 input_int();
public static float64 input_double();
public static bool input_bool();
public static void clear();
public static void flush();
public static void set_color(ConsoleColor color);
public static void reset_color();
public static void set_cursor_position(int32 row, int32 col);
public static void set_title(string title_text);
public static void set_title(String title_text);
```
