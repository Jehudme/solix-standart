# `Environment`

> [!NOTE]
> Package: `solix.system` · Source: `src/system/Environment.slx`

## Class `Environment`

```solix
public class Environment
```

### Public Methods & Constructors

```solix
public static String get_env(String key_name);
public static String get_env(string key_name);
public static String get_environment_variable(String key_name);
public static String get_environment_variable(string key_name);
public static bool has_environment_variable(String key_name);
public static bool has_environment_variable(string key_name);
public static void set_env(String key_name, String variable_value);
public static void set_env(string key_name, string variable_value);
public static void set_environment_variable(String key_name, String variable_value);
public static void set_environment_variable(string key_name, string variable_value);
public static HashMap<String, String> get_all_env();
public static List<String> get_command_line_args();
public static List<String> get_args();
public static String os_name();
public static String os_version();
public static bool is_windows();
public static bool is_linux();
public static bool is_macos();
public static int32 processor_count();
public static int64 process_id();
public static void exit_process(int32 exit_code);
public static String get_current_directory();
public static String get_temp_directory();
public static bool is_slxpac();
public static bool is_container_slxpac();
public static bool is_container_slxarc();
public static String get_container_kind();
```
