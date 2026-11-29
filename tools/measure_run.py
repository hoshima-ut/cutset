"""Run a script against a live app: drive each step, time the task and its waits."""

import time

from measure_app import ControlError
from measure_steps import POINTER, step, tally

POLL = 0.02
# Two screen updates at 60 Hz: an input answered within this was accepted at once.
ACCEPT = 2 / 60


class Context:
    """What scripts drive: the app's control channel plus values the task stored on the way."""

    def __init__(self, app, values=None):
        self.app, self.client = app, app.client
        self.values = dict(values or {})

    def key(self, combo):
        self.client.call("ui.key", {"key": combo})

    def type(self, text):
        self.client.call("ui.type", {"text": text})

    def click(self, target, count=1):
        # a person clicks what is drawn: read the element from a drawn frame first, so a click
        # sent in the frame a screen changes does not land on the previous layout
        if "id" in target and not self.has(target["id"]):
            raise ControlError(f"{target['id']} is not on screen")
        # the pointer arrives before it presses (moves are not counted)
        self.client.call("ui.move", target)
        self.client.call("ui.click", dict(target, count=count))

    def drag(self, source, destination):
        self.client.call("ui.drag", {"from": source, "to": destination, "steps": 12})

    def resolve(self, target):
        """An element id → `{id}`; a point dict stays; a callable is asked."""
        if callable(target):
            target = target(self)
        return {"id": target} if isinstance(target, str) else target

    def inspect(self):
        return self.client.call("ui.inspect")

    def elements(self, prefix):
        return self.client.call("ui.elements", {"prefix": prefix})

    def has(self, element):
        return any(row.get("id") == element for row in self.elements(element))

    def execute(self, command, params=None):
        return self.client.execute(command, params)


def launch(label="アプリを起動する（Dockのアイコンをクリック）"):
    """Start the app process: the person's one click on its icon; it ends when the channel opens."""
    def drive(ctx):
        ctx.app.start()
        ctx.app.wait_listening()
    return step("launch", POINTER, 1, label, drive, standIn=True, waits=True)


def status(ctx):
    """The status line, to say why a wait did not end."""
    try:
        return ctx.inspect()["ui"]["status"]
    except (ControlError, KeyError, TypeError, AttributeError):
        return "unknown"


def execute(ctx, row):
    """Run one step; return the seconds it spent waiting on the app."""
    if row["kind"] == "mark":
        return 0.0
    if row["kind"] == "wait":
        started = time.monotonic()
        deadline = started + row["timeout"]
        while True:
            try:
                if row["until"](ctx):
                    return time.monotonic() - started
            except (ControlError, OSError):
                pass  # the app is busy: still waiting
            if time.monotonic() > deadline:
                raise ControlError(f"timed out: {row['label']} (status: {status(ctx)})")
            time.sleep(POLL)
    started = time.monotonic()
    row["drive"](ctx)
    spent = time.monotonic() - started
    if row.get("waits") or row.get("standIn"):
        # a stand-in runs the command the input runs: its time is the app at work
        return spent
    # an input is accepted within two screen updates; longer, the app was busy with it
    return max(0.0, spent - ACCEPT * row.get("requests", 1))


def run(ctx, script):
    """Drive `script`; the clock starts at its `mark` (else its first step) and stops at its end."""
    marks = [n for n, row in enumerate(script) if row["kind"] == "mark"]
    start_at = marks[0] if marks else 0
    started, waited, log = None, 0.0, []
    for n, row in enumerate(script):
        if n == start_at:
            started = time.monotonic()
        try:
            spent = execute(ctx, row)
        except ControlError as error:
            raise ControlError(f"step {n + 1} ({row['label']}): {error}") from error
        if started is not None:
            waited += spent
        log.append({"step": row["label"], "kind": row["kind"], "count": row["count"],
                    "waitSeconds": round(spent, 3)})
    wall = time.monotonic() - started
    return dict(tally(script[start_at:]), seconds=round(wall, 3), waitSeconds=round(waited, 3), log=log)
