# Words of the code

```admonish abstract title="In short"
- Words of programming, Windows and this project's code.
- In alphabetical order.
- Words about time and activity are on [the page before](tracking.md).
```

## A to F

| Word | Meaning |
| --- | --- |
| **Clock, monotonic** | A clock that only runs forward and can't be set. Good for measuring how long something took. |
| **Clock, wall** | The time of day. It can jump, when you or Windows set it. |
| **Collector** | The part that turns heartbeats into segments. The heart of the app. |
| **Command** | A Rust function that the user interface can call. |
| **Crate** | A Rust package. |
| **Dev, prod** | The two *flavours*: the version for development and the installed one. Each has its own data. |
| **Dictionary** | The part that gives each name (app, title, site, page) its number in the database. |
| **Draft** | A heartbeat on its way through the collector, before the gate. The stages add to it. |
| **Event** | A message from Rust to the user interface. Also: a *system event* from Windows, like lock or sleep. |
| **Flush** | Writing what waits in memory to the database. |

## G to O

| Word | Meaning |
| --- | --- |
| **Gate** | The privacy gate. The only way for a name to get into the database. |
| **Hub** | The part that knows all connected browsers. |
| **Id** | The number of a row in a table. |
| **Journal** | The part that collects finished segments and writes them in batches. |
| **Key (of a segment)** | Everything that has to stay equal for a segment to go on: layer, state, app, title, page and a few more. |
| **Live snapshot** | What the collector has in memory at one moment, for the user interface. |
| **Manifest** | The list of what a module adds to the user interface: menu entries, settings, cards. |
| **Merger** | The part that decides: longer segment or a new one? |
| **Migration** | A numbered SQL file that changes the tables. |
| **Module** | A part of the app that can be switched off while it runs, such as Browser or Sound. |
| **Native host** | The small program that the browser starts, `native-host.exe`. It passes messages on. |
| **Native Messaging** | The browsers' own way for an extension to talk to a program. |
| **Overlay** | The small panel that floats over other windows. |

## P to Z

| Word | Meaning |
| --- | --- |
| **Pipe** | A connection between two programs on the same PC. Here: native host and app. |
| **Raw Input** | The Windows function that reports mouse and keyboard with the device they come from. It shows which input is real. |
| **Sampler** | The thread that builds a heartbeat once a second. |
| **Shell** | In this project: `app/src-tauri`, the program around the crates. In Windows: desktop and taskbar. |
| **Stage** | A step that adds to the draft what one part knows: browser, video, background. |
| **Thread** | A line of work that runs beside others in the same program. |
| **Trait** | A list of functions that a type promises to have. |
| **Transaction** | Several changes to the database that happen together or not at all. |
| **WAL** | "Write-ahead log". A way SQLite works, in which reading and writing don't block each other. |
| **WebView** | A browser engine inside a program's window. It shows the dashboard. |

## If you know Java

The nearest Java word for each Rust word. They are close, not equal; the pages on [values](../start/rust-values.md) and [behavior](../start/rust-behavior.md) name the differences.

| Rust | Java |
| --- | --- |
| `struct` | class or `record` |
| `enum` without values | `enum` |
| `enum` with values | `sealed interface` with records |
| `Option<T>` | `Optional<T>` |
| `Result<T, E>` and `?` | checked exception, as a return value |
| `match` | `switch` with patterns |
| `trait` | `interface` |
| `Box<dyn Stage>` | a variable of the interface type |
| `impl Segment { … }` | the methods of a class |
| crate, `Cargo.toml` | Maven module or JAR, `pom.xml` |
| module (`mod`) | package |
| owner, borrow (`&`) | nothing like it: Java shares references, the garbage collector cleans up |
| `Arc<T>` | an object shared by several threads, with a count of its users |
| `Mutex<T>` | a lock that holds the data it protects |
| channel (`mpsc`) | `BlockingQueue` with one consumer |
| `Vec<T>`, `HashMap<K, V>` | `ArrayList<T>`, `HashMap<K, V>` |

## Read next

- [Words of tracking](tracking.md)
- [Welcome](../../index.md)
