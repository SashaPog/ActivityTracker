# Trust synthetic input

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 19, 2026, and may change.
```

```admonish abstract title="In short"
- Today only real devices count as input. Input made by a program is ignored.
- That is right for games that fake input, but wrong for remote control and the on-screen keyboard.
- A setting will let you say: "from this program, it counts".
- It is off by default.
```

## The problem

Windows marks input that comes from a program instead of a device. The app ignores it, and for good reason: Aion 2 moves the mouse by itself about every 50 seconds. If that counted, you would never be AFK.

But some people really work that way:

| Situation | Is somebody there? | Counts today |
| --- | --- | --- |
| A game moves the mouse by itself | no | no, right |
| You control this PC with TeamViewer or Parsec | **yes** | no, **wrong** |
| You type on the on-screen keyboard | **yes** | no, **wrong** |

## How it is meant to work

Two settings:

1. A list of apps whose synthetic input counts.
2. A switch "trust all synthetic input".

## Example: the on-screen keyboard

You type with it for 10 minutes. Its program is `osk.exe`.

| | Without exception | With `osk.exe` on the list |
| --- | --- | --- |
| 10:00–10:10 | afk | **active** |

A game that fakes input still doesn't count, since it isn't on the list. With the **switch** for everything it would.

```admonish warning title="Watch out"
The switch for everything brings the old problem back: an idle player in Aion 2 would be *active* all night. So the list is the better way, and the switch is off by default.
```

## What is decided

- Both, the list and the switch. Both off at first.
- It is a setting of the core and not a module, because input is always on.
- The log goes on noting how much synthetic input there was, so you can find out which app needs it.

## What is open

How the list recognizes a program. Windows says **that** input is synthetic, but not **which program** made it, and while you type with the on-screen keyboard another window is in front, not `osk.exe`. Remote control has the same problem.

Decided on December 19: the task starts by finding that out. If there is no reliable way, only the switch is built, and the owner is asked about the list.

**Tasks:** 7.11.

## Read next

- [Polish](polish.md)
- [Real input](../features/input.md): how it works today
- [Decision: only real input counts](../../decisions/raw-input.md)
