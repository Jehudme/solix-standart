# `Process`

> [!NOTE]
> Package: `solix.system` · Source: `src/system/Process.slx`

## Class `Process`

```solix
public class Process
```

### Public Methods & Constructors

```solix
public Process(string command_text);
public Process(String command_object);
public Process(String command_object, List<String> arguments);
public Process(string command_text, List<String> arguments);
public void add_argument(string argument_text);
public void add_argument(String argument_object);
public void start();
public int32 wait_for_exit();
public String get_stdout();
public String get_stderr();
public bool kill();
public ProcessResult execute();
public static ProcessResult run(string command_text);
public static ProcessResult run(String command_object);
public static ProcessResult run(String command_object, List<String> arguments);
```
