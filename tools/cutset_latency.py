#!/usr/bin/env python3
"""Measure input-to-picture latency in a running Cutset over its control channel.

docs/architecture/editor-ux.md (評価のしかた 3): for each gesture the script clears the app's
recorder (`perf.latency`), sends the gesture's input through the control channel and reads the
report back: cue (合図の遅れ) and content (中身の遅れ) p50/p95/p99 in ms and 60 Hz refreshes, and
the verdict against the design's lines. Control-channel input enters the app at the start of a UI
pass, not at a random point of a refresh as a device's does: the numbers leave out OS delivery and
that wait (the 240 fps camera check covers them).

Start the app with `--control <port>` and FILMCRAFT_CONTROL_TOKEN in the environment, open the
project, then run `python3 tools/cutset_latency.py --port <port>`. Output is JSON. Each drag checks
that it really dragged (`reproduced`); one that did not gets no verdict, and `rulerClicks` (clicks
walking along the ruler) stands in for the moves of a playhead drag.
"""

import argparse
import json
import os
import socket
import sys
import time

# The design's lines, in 60 Hz refreshes: cue p95 and p99, content p95 with local media.
CUE_P95, CUE_P99, CONTENT_P95 = 1, 2, 2
SETTLE_S = 6.0
VALUE_OFFSET = 22
GESTURES = ("playheadDrag", "rulerClicks", "step", "jkl", "valueDrag", "zoom")


class Client:
    """One connection to the control channel: a JSON request per line, a JSON reply per line."""

    def __init__(self, port, token, host="127.0.0.1", timeout=90.0):
        self.sock = socket.create_connection((host, port), timeout=timeout)
        self.reader = self.sock.makefile("r", encoding="utf-8")
        self.token = token
        self.next_id = 0

    def call(self, method, params=None):
        self.next_id += 1
        line = json.dumps({"id": self.next_id, "token": self.token, "method": method, "params": params or {}})
        self.sock.sendall(line.encode() + b"\n")
        reply = self.reader.readline()
        if not reply:
            raise ConnectionError("the control channel closed")
        return json.loads(reply)

    def ok(self, method, params=None):
        reply = self.call(method, params)
        if not reply.get("ok"):
            raise RuntimeError(f"{method} failed: {reply.get('error')}")
        return reply.get("result")

    def close(self):
        self.reader.close()
        self.sock.close()


def element(client, ident):
    """The rect `[x, y, w, h]` of the element `ident`, or a ValueError."""
    for row in client.ok("ui.elements", {"prefix": ident}):
        if row.get("id") == ident:
            return row["rect"]
    raise ValueError(f"no element {ident} on screen")


def playhead_frame(client):
    return client.ok("perf.stats")["monitor"]["playheadFrame"]


def playhead_drag(client, reps):
    """Drag along the ruler, right then left. Reproduced when each drag ends where it was dropped:
    the rightward drags leave the playhead further right than the leftward ones."""
    x, y, w, h = element(client, "timeline.ruler")
    ends = []
    for i in range(reps):
        a, b = (0.2, 0.8) if i % 2 == 0 else (0.8, 0.2)
        client.ok("ui.drag", {"from": {"x": x + w * a, "y": y + h / 2}, "to": {"x": x + w * b, "y": y + h / 2}, "steps": 30})
        ends.append(playhead_frame(client))
    return min(ends[0::2]) > max(ends[1::2] or [-1])


def ruler_clicks(client, reps):
    """A stand-in for a drag's moves: clicks walking along the ruler, each moving the playhead."""
    x, y, w, h = element(client, "timeline.ruler")
    for i in range(reps):
        client.ok("ui.click", {"x": x + w * (0.1 + 0.8 * i / max(reps - 1, 1)), "y": y + h / 2})
    return True


def step(client, reps):
    for i in range(reps):
        client.ok("ui.key", {"key": "Right" if i % 2 == 0 else "Left"})
        time.sleep(0.1)
    return True


def jkl(client, reps):
    for _ in range(reps):
        for key in ("L", "K", "J", "K"):
            client.ok("ui.key", {"key": key})
            time.sleep(0.4)
    return True


def first_video_clip(client):
    tracks = client.ok("engine.execute", {"command": "sequence.inspect", "params": {}})["video"]
    items = [item for track in tracks for item in track["items"]]
    if not items:
        raise ValueError("the sequence has no video clip to drag a value of")
    return items[0]


def select_first_video_clip(client):
    """Select the first clip of the first video track and show Effect Controls for it."""
    client.ok("ui.click", client.ok("ui.timeline.locate", {"clip": first_video_clip(client)["clip"]}))
    client.ok("ui.panel.show", {"panel": "EffectControls"})


def motion_scale(client):
    effects = first_video_clip(client).get("effects", [])
    return next((e["params"]["scale"]["value"] for e in effects if e.get("effect") == "motion"), None)


def value_drag(client, reps, value):
    """Drag a number right then left. Reproduced when the drags change it."""
    # the number has no element of its own: it starts just right of its name
    x, y, w, h = element(client, value)
    x, y = x + w + VALUE_OFFSET, y + h / 2
    seen = {motion_scale(client)}
    for i in range(reps):
        dx = 120 if i % 2 == 0 else -120
        client.ok("ui.drag", {"from": {"x": x, "y": y}, "to": {"x": x + dx, "y": y}, "steps": 30})
        seen.add(motion_scale(client))
    # a press without a drag opens the number for typing: leave it
    client.ok("ui.key", {"key": "Escape"})
    return len(seen) > 1


def zoom(client, reps):
    for i in range(reps):
        client.ok("ui.key", {"key": "=" if i % 2 == 0 else "-"})
        time.sleep(0.1)
    return True


def settle(client):
    """Wait until no input waits for its frames (or SETTLE_S), then read and clear the report."""
    deadline = time.monotonic() + SETTLE_S
    while client.ok("perf.latency")["waiting"] > 0 and time.monotonic() < deadline:
        time.sleep(0.05)
    return client.ok("perf.latency", {"reset": True})


def verdict(report, media_local=True):
    """Pass/fail of a report against the design's lines; `None` where there are no samples."""
    cue = report["cue"]["refreshes"]
    content = report["content"]["refreshes"]
    cue_ok = None if cue["p95"] is None else cue["p95"] <= CUE_P95 and cue["p99"] <= CUE_P99
    if content["p95"] is None or not media_local:
        content_ok = None
    else:
        content_ok = content["p95"] <= CONTENT_P95
    return {"cue": cue_ok, "content": content_ok}


def row(name, report, reproduced=True, media_local=True):
    """The figures of one gesture for the record. A gesture the control channel could not
    reproduce (a drag released early) keeps its figures but gets no verdict."""
    pick = lambda part: {"count": report[part]["count"], "ms": report[part]["ms"], "refreshes": report[part]["refreshes"],
                         "missed": report[part]["missed"]}
    judged = verdict(report, media_local) if reproduced else {"cue": None, "content": None}
    return {"gesture": name, "reproduced": reproduced, "cue": pick("cue"), "content": pick("content"),
            "unchanged": report["unchanged"], "timedOut": report["timedOut"], "dropped": report["dropped"],
            "pass": judged}


def run(client, gestures, reps, value):
    client.ok("ui.playback", {"action": "stop"})
    rows = []
    for name in gestures:
        if name == "valueDrag":
            select_first_video_clip(client)
        client.ok("perf.latency", {"reset": True, "label": name})
        if name == "playheadDrag":
            reproduced = playhead_drag(client, reps)
        elif name == "rulerClicks":
            reproduced = ruler_clicks(client, reps * 4)
        elif name == "step":
            reproduced = step(client, reps * 4)
        elif name == "jkl":
            reproduced = jkl(client, reps)
        elif name == "valueDrag":
            reproduced = value_drag(client, reps, value)
        else:
            reproduced = zoom(client, reps * 4)
        rows.append(row(name, settle(client), reproduced))
        client.ok("ui.playback", {"action": "stop"})
    return rows


def parse(argv):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--port", type=int, required=True)
    p.add_argument("--reps", type=int, default=10, help="repetitions of each gesture (keys: 4x)")
    p.add_argument("--gesture", action="append", choices=GESTURES, help="only these (default: all)")
    p.add_argument("--value", default="effectControls.motion.0.scale.name",
                   help="the name element of the Effect Controls number dragged for valueDrag")
    args = p.parse_args(argv)
    if not 1 <= args.reps <= 200:
        p.error("--reps must be 1 to 200")
    return args


def main(argv=None):
    args = parse(argv)
    token = os.environ.get("FILMCRAFT_CONTROL_TOKEN")
    if not token:
        print(json.dumps({"ok": False, "error": "FILMCRAFT_CONTROL_TOKEN is not set"}))
        return 2
    client = Client(args.port, token)
    try:
        rows = run(client, args.gesture or GESTURES, args.reps, args.value)
    except (OSError, RuntimeError, ValueError) as e:
        print(json.dumps({"ok": False, "error": str(e)}))
        return 1
    finally:
        client.close()
    print(json.dumps({"ok": True, "refreshHz": 60, "gestures": rows}, ensure_ascii=False, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
