"""Scripts ("台本") of user input and the counting rules of docs/architecture/editor-ux.md 評価のしかた 2.

A script is a list of steps. Each input step names what a person does (a key combination, a click,
a drag, typed characters, input-method keys) and how the measurement drives the app to the same
effect over the control channel. Waits and checks are steps too: they count no input, and the
time they take is the app not accepting input ("待ち秒").

Counting rules (design, 数え方):
- a key press with its modifiers is one step; each typed character is one step;
- an input method's conversion and commit keys are steps as well;
- a click, a drag and one continuous scroll are one step each; pointer moves are not counted;
- a change between keyboard and pointer is counted separately ("持ち替え").
"""

KEYBOARD, POINTER = "keyboard", "pointer"


def step(kind, device, count, label, drive=None, **extra):
    """One scripted step: `drive(ctx)` performs it; `count` inputs on `device` (None: no input)."""
    if device not in (KEYBOARD, POINTER, None):
        raise ValueError(f"unknown device {device!r}")
    if not isinstance(count, int) or count < 0 or (device is None) != (count == 0):
        raise ValueError(f"{label}: a step with input has a device and a positive count")
    return dict(kind=kind, device=device, count=count, label=label, drive=drive, **extra)


def key(combo, label=None):
    """A key combination such as `Cmd+K` or `Enter`: one step."""
    return step("key", KEYBOARD, 1, label or combo, lambda ctx: ctx.key(combo), combo=combo)


def keys(combo, times, label=None):
    """The same combination pressed `times` times: `times` steps."""
    def drive(ctx):
        for _ in range(times):
            ctx.key(combo)
    return step("key", KEYBOARD, times, label or f"{combo} ×{times}", drive, combo=combo, requests=times)


def type_text(text, label=None):
    """Characters typed one by one: one step each."""
    if not text:
        raise ValueError("nothing to type")
    return step("type", KEYBOARD, len(text), label or f"type {text!r}", lambda ctx: ctx.type(text))


def ime(reading, commit, conversions=1, label=None):
    """Japanese input: the romaji `reading`, `conversions` conversion keys and one commit key.

    The control channel has no input-method events, so the committed text is sent as typed text;
    the count is what a person presses: each romaji character, each conversion and the commit.
    """
    if not reading or conversions < 0:
        raise ValueError("an input method step needs a reading")
    count = len(reading) + conversions + 1
    return step("ime", KEYBOARD, count, label or f"IME {reading} → {commit}",
                lambda ctx: ctx.type(commit), reading=reading, commit=commit)


def click(target, label=None, count=1):
    """A click (`count` 2 is a double-click, still one step) on an element id or a resolver."""
    def drive(ctx):
        ctx.click(ctx.resolve(target), count)
    return step("click", POINTER, 1, label or f"click {target}", drive)


def drag(source, destination, label=None):
    """Press, move and release: one step. `source` and `destination` are points or resolvers."""
    def drive(ctx):
        ctx.drag(ctx.resolve(source), ctx.resolve(destination))
    return step("drag", POINTER, 1, label or "drag", drive)


def os_dialog(route, action, label):
    """A native file dialog, which the control channel cannot drive: `action(ctx)` runs the command
    the dialog's answer runs. Counted as the dialog's own minimum, starting in the folder it
    remembers: keyboard, the first three letters of the name and Return; pointer, a click on the
    file and on the confirm button."""
    if route == "keys":
        return step("dialog", KEYBOARD, 4, label + " (OSの窓：名前の3文字＋Return)", action, standIn=True)
    return step("dialog", POINTER, 2, label + " (OSの窓：ファイルと確定をクリック)", action, standIn=True)


def wait(label, until, timeout=60.0):
    """Wait until `until(ctx)` is true: the app is not accepting input meanwhile (待ち秒)."""
    return step("wait", None, 0, label, None, until=until, timeout=timeout)


def mark(label):
    """Where the task's clock starts (開始) when it is not the first step."""
    return step("mark", None, 0, label)


def tally(script):
    """Inputs per device, keyboard↔pointer changes, and the total (inputs + changes)."""
    counts = {KEYBOARD: 0, POINTER: 0}
    changes, previous = 0, None
    for row in script:
        device = row["device"]
        if device is None:
            continue
        counts[device] += row["count"]
        if previous is not None and device != previous:
            changes += 1
        previous = device
    inputs = counts[KEYBOARD] + counts[POINTER]
    return {"keyboard": counts[KEYBOARD], "pointer": counts[POINTER], "inputs": inputs,
            "switches": changes, "total": inputs + changes,
            "standIns": sum(1 for row in script if row.get("standIn"))}
