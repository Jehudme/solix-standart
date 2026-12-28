# `DateTime`

> [!NOTE]
> Package: `solix.time` · Source: `src/time/DateTime.slx`

## Class `DateTime`

```solix
public class DateTime implements IStringable, IEquatable<DateTime>, IComparable<DateTime>, ICloneable<DateTime>
```

### Public Methods & Constructors

```solix
public DateTime(int64 epoch_ms, bool is_utc);
public static DateTime now();
public static DateTime now_local();
public static DateTime now_utc();
public static DateTime utc_now();
public static DateTime from_epoch_millis(int64 epoch_ms, bool is_utc);
public int64 epoch_millis();
public bool is_utc();
public int32 year();
public int32 month();
public int32 day();
public int32 hour();
public int32 minute();
public int32 second();
public int32 millisecond();
public DateTime add(Duration duration);
public DateTime subtract(Duration duration);
public Duration subtract(DateTime earlier_time);
public DateTime operator+(Duration duration);
public DateTime operator-(Duration duration);
public Duration operator-(DateTime earlier_time);
public bool equals(DateTime other_time);
public bool operator==(DateTime other_time);
public bool operator!=(DateTime other_time);
public int32 compare_to(DateTime other_time);
public bool operator<(DateTime other_time);
public bool operator<=(DateTime other_time);
public bool operator>(DateTime other_time);
public bool operator>=(DateTime other_time);
public DateTime clone();
public String to_iso_string();
public String to_string();
```
