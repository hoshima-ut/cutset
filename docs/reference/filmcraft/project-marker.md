# Open-elsewhere marker

While the desktop app has a project open, it keeps a small JSON file beside the project file so
another machine (or another running app on the same machine) can see the project is in use.
Code: `crates/engine/src/project_marker.rs`. Home shows the mark (`docs/architecture/editor-ux.md`,
#52).

## File

`<project file name>.lock` in the project's folder, for example `Interview.fcproj.lock`. It is a
visible file on purpose: on shared storage people can see it and remove it by hand.

```json
{
  "format": 1,
  "app": "Cutset",
  "machine": "edit-bay-2",
  "pid": 4242,
  "opened": "2026-11-29T09:12:00Z",
  "refreshed": "2026-11-29T09:22:00Z"
}
```

- `machine` is the computer's host name. No user name or e-mail is written. A host name chosen
  after a person (macOS's default "Name's MacBook") does show that name to whoever can read the
  folder; rename the computer to avoid it.
- `opened` and `refreshed` are RFC 3339 times in UTC (chrono).
- Readers ignore fields they do not know; files over 4 KiB or that do not parse are not markers.

## Life

- Written when a project opens (also after Save As and Open as Copy, for the new file), rewritten
  every 10 minutes (`refreshed`), removed when the project closes, another opens, or the session
  ends (quit). A folder that cannot be written opens without a marker.
- Only sessions that enable markers write them: the desktop app (`FilmcraftApp::new`). The CLI,
  the control channel's own commands and tests run in sessions that keep none, unless a host
  enables them.

## Reading

A marker is **live** (the project is open somewhere else) unless:

- it is this process's own (same `machine` and `pid`);
- `refreshed` is more than 1 hour old (the app crashed, the machine slept or lost the volume);
- it is from this machine and its `pid` no longer runs (a crash here); checked on Unix, taken to
  run elsewhere, where it goes stale by age;
- it cannot be read.

A stale marker is ignored and replaced by the next open. A live marker is never overwritten or
removed by another process, and never blocks opening.

## Commands

| Command | Does |
| --- | --- |
| `file.projectMarker {path}` | `{openElsewhere, marker, markerFile}`: whether a live marker of another process is beside `path` |
| `file.openAsCopy {path, open?}` | copies the project file beside itself as `Name (copy).fcproj`, `Name (copy 2).fcproj`, … and opens the copy (unless `open` is false); media paths stay right as the folder is the same, the original and its marker are not touched |

`file.open` opens a project with a live marker too (Open Anyway): the other process's marker
stays, and this session writes none for it. There is no read-only mode.
