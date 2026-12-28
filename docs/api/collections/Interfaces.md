# `Interfaces`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/Interfaces.slx`

## Interface `IIterator<T>`

```solix
public interface IIterator<T>
```

## Interface `IIterable<T>`

```solix
public interface IIterable<T>
```

## Interface `IReadOnlyCollection<T>`

```solix
public interface IReadOnlyCollection<T> extends IIterable<T>, IStringable
```

## Interface `ICollection<T>`

```solix
public interface ICollection<T> extends IReadOnlyCollection<T>
```

## Interface `IList<T>`

```solix
public interface IList<T> extends ICollection<T>
```

## Interface `IDeque<T>`

```solix
public interface IDeque<T> extends ICollection<T>
```

## Interface `ISet<T>`

```solix
public interface ISet<T> extends IReadOnlyCollection<T>
```

## Interface `IMap<K, V>`

```solix
public interface IMap<K, V> extends IStringable
```
