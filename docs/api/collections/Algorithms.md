# `Algorithms`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/Algorithms.slx`

## Class `Algorithms`

```solix
public class Algorithms
```

### Public Methods & Constructors

```solix
public static void reverse<T>(List<T> list);
public static void swap<T>(List<T> list, int32 first_index, int32 second_index);
public static void fill<T>(List<T> list, T value);
public static void copy<T>(List<T> source, List<T> destination);
public static void sort_int32(List<int32> list);
public static void sort_int64(List<int64> list);
public static void sort_float64(List<float64> list);
public static void sort<T>(List<T> list, int32(*)(T, T) comparator);
public static int32 binary_search_int32(List<int32> list, int32 target_value);
public static int32 binary_search_int64(List<int64> list, int64 target_value);
public static int32 binary_search<T>(List<T> list, T target_value, int32(*)(T, T) comparator);
public static T min<T>(List<T> list, int32(*)(T, T) comparator);
public static T max<T>(List<T> list, int32(*)(T, T) comparator);
public static bool equals<T>(List<T> first_list, List<T> second_list, bool(*)(T, T) equality_checker);
public static bool is_sorted<T>(List<T> list, int32(*)(T, T) comparator);
public static void shuffle<T>(List<T> list);
```
