# `ProcessResult`

> [!NOTE]
> Package: `solix.system` · Source: `src/system/ProcessResult.slx`

## Class `ProcessResult`

```solix
public class ProcessResult implements IStringable
```

### Fields

```solix
public int32 exit_code;
public String standard_output;
public String standard_error;
```

### Public Methods & Constructors

```solix
public ProcessResult();
public ProcessResult(int32 exit_code, String standard_output, String standard_error);
public bool success();
public String to_string();
```
