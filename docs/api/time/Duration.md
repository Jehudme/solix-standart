# `Duration`

> [!NOTE]
> Package: `solix.time` · Source: `src/time/Duration.slx`

## Class `Duration`

```solix
public class Duration implements IStringable, IEquatable<Duration>, IComparable<Duration>, ICloneable<Duration>
```

### Fields

```solix
public int64 nanoseconds;
```

### Public Methods & Constructors

```solix
public Duration();
public Duration(int64 nanos);
public static Duration from_nanos(int64 nanos);
public static Duration from_millis(int64 millis);
public static Duration from_seconds(int64 seconds);
public static Duration from_minutes(int64 minutes);
public static Duration from_hours(int64 hours);
public static Duration from_days(int64 days);
public static Duration zero();
public int64 to_nanoseconds();
public int64 to_milliseconds();
public int64 to_seconds();
public int64 to_minutes();
public int64 to_hours();
public int64 to_days();
public Duration add(Duration other_duration);
public Duration subtract(Duration other_duration);
public Duration multiply(int64 scale_factor);
public Duration divide(int64 divisor_factor);
public Duration operator+(Duration other_duration);
public Duration operator-(Duration other_duration);
public Duration operator*(int64 scale_factor);
public Duration operator/(int64 divisor_factor);
public bool equals(Duration other_duration);
public bool operator==(Duration other_duration);
public bool operator!=(Duration other_duration);
public int32 compare_to(Duration other_duration);
public bool operator<(Duration other_duration);
public bool operator<=(Duration other_duration);
public bool operator>(Duration other_duration);
public bool operator>=(Duration other_duration);
public Duration clone();
public String to_string();
```
