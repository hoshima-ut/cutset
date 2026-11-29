#!/usr/bin/env python3
"""Measure step counts and seconds of the seven editor-UX tasks (docs/verification/ux-measure.md).

    python3 tools/cutset_measure.py prepare --binary target/debug/filmcraft --work target/ux-measure
    python3 tools/cutset_measure.py run --binary target/debug/filmcraft --version main \
        --work target/ux-measure --out target/ux-measure/main.json
    python3 tools/cutset_measure.py report target/ux-measure/baseline.json target/ux-measure/main.json

`prepare` makes the synthetic media with ffmpeg and saves the base projects through the app.
`run` drives each task's scripts twice per route and base project, and fails a task whose two
runs differ in step count or whose end condition does not hold. Debug builds only; media and
results stay under the work folder (never committed).
"""

import argparse
import json
from pathlib import Path
import platform
import subprocess
import sys

from measure_app import NO_PASS, App, ControlError, free_port
import measure_fixtures as fixtures
from measure_run import Context, run
from measure_tasks import TASKS

BASES = {"pilot": "interview-64s", "long": "synthetic-2h"}
# Which tasks each base project measures: the long project has no captions and its media are
# not imported one by one.
PLAN = {"pilot": list(TASKS), "long": ["resume-launch", "resume-home", "xml", "ripple", "relink", "export"]}
ROUTES = ("keys", "screen")
ROUTE_NAMES = {"keys": "キー", "screen": "画面"}
RUNS = 2


def paths(work):
    work = Path(work).resolve()
    return {"work": work, "media": work / "media" / "volume", "projects": work / "projects",
            "runs": work / "runs"}


def prepare(binary, work):
    where = paths(work)
    where["projects"].mkdir(parents=True, exist_ok=True)
    fixtures.pilot_media(where["media"] / "pilot")
    clips = fixtures.long_media(where["media"] / "long")
    app = App(binary, where["work"] / "profile-prepare", free_port(), log=where["work"] / "prepare.log")
    app.start()
    try:
        app.wait_listening()
        app.client.timeout = 600
        app.client.connect()
        for name, build in (("interview-64s", lambda: fixtures.build_pilot(app.client, where["media"] / "pilot", where["projects"] / "interview-64s.fcproj")),
                            ("synthetic-2h", lambda: fixtures.build_long(app.client, clips, where["projects"] / "synthetic-2h.fcproj"))):
            build()
            app.client.execute("file.exportFcp7Xml", {"path": str(where["projects"] / f"{name}.xml")})
    finally:
        app.stop()
    return {"projects": sorted(p.name for p in where["projects"].iterdir())}


def machine():
    chip = subprocess.run(["sysctl", "-n", "machdep.cpu.brand_string"], capture_output=True, text=True).stdout.strip()
    memory = subprocess.run(["sysctl", "-n", "hw.memsize"], capture_output=True, text=True).stdout.strip()
    return {"chip": chip or platform.processor(), "memoryGB": round(int(memory or 0) / 2**30),
            "os": f"{platform.system()} {platform.mac_ver()[0]}", "python": platform.python_version()}


def measure_task(app, ctx, task, version, route, base):
    """One run: setup (untimed), the script, the end condition; then the task's teardown."""
    _, setup, script_for, teardown = TASKS[task]
    script = script_for(version, route)
    if script is None:
        return None
    if task == "resume-launch":
        cold_setup(app, ctx, base)
    elif setup is not None:
        setup(ctx, BASES[base])
    try:
        return run(ctx, script)
    finally:
        if teardown is not None:
            try:
                teardown(ctx)
            except (ControlError, OSError):
                pass


def cold_setup(app, ctx, base):
    """The project was the last one open; the app is quit, so the script starts it again."""
    from measure_tasks import fresh_copy, open_project
    if app.process is None:
        app.start()
        app.wait_listening()
    path = fresh_copy(ctx, BASES[base])
    open_project(ctx, path, "import")
    app.stop()


def ensure_running(app):
    if app.process is None or app.process.poll() is not None:
        app.process = None
        app.start()
        app.wait_listening()


def measure(binary, version, work, tasks, bases):
    where = paths(work)
    where["runs"].mkdir(parents=True, exist_ok=True)
    results = []
    for base in bases:
        app = App(binary, where["work"] / f"profile-{version}-{base}", free_port(),
                  log=where["work"] / f"{version}-{base}.log")
        try:
            for task in [t for t in PLAN[base] if t in tasks]:
                for route in ROUTES:
                    results.append(measure_route(app, where, task, version, route, base))
        finally:
            app.stop()
    return results


def attempt(app, ctx, task, version, route, base):
    try:
        return measure_task(app, ctx, task, version, route, base)
    except (ControlError, OSError, KeyError, IndexError, StopIteration, RuntimeError) as error:
        return {"error": f"{type(error).__name__}: {error}"}


def measure_route(app, where, task, version, route, base):
    row = {"task": task, "title": TASKS[task][0], "base": base, "route": route, "runs": []}
    for n in range(RUNS):
        ensure_running(app)
        ctx = Context(app, dict(where, version=version, run=f"{version}-{base}-{task}-{route}-{n}"))
        stalls = app.client.stalls
        result = attempt(app, ctx, task, version, route, base)
        if result is not None and NO_PASS in result.get("error", ""):
            # the window stopped drawing: start the app again and run once more; both are kept
            failed = result["error"]
            app.stop()
            ensure_running(app)
            result = attempt(app, ctx, task, version, route, base)
            result["restartedAfter"] = failed
        if result is None:
            row["unavailable"] = True
            break
        result["stalls"] = app.client.stalls - stalls
        row["runs"].append(result)
        print(json.dumps({k: row[k] for k in ("task", "base", "route")} | {"run": n} |
                         {k: result.get(k) for k in ("total", "seconds", "waitSeconds", "error")},
                         ensure_ascii=False), file=sys.stderr)
    good = [r for r in row["runs"] if "error" not in r]
    row["ok"] = len(good) == RUNS and len({r["total"] for r in good}) == 1
    return row


def summary(row):
    good = [r for r in row["runs"] if "error" not in r]
    if not good:
        return None
    first = good[0]
    return {"total": first["total"], "keyboard": first["keyboard"], "pointer": first["pointer"],
            "switches": first["switches"], "standIns": first["standIns"],
            "seconds": [r["seconds"] for r in good], "waitSeconds": [r["waitSeconds"] for r in good]}


def report(files):
    """Markdown tables, one per base project: per task and route, each version's cell."""
    data = [json.loads(Path(f).read_text(encoding="utf-8")) for f in files]
    idents = []
    for d in data:
        for row in d["results"]:
            ident = (row["base"], row["task"], row["route"])
            if ident not in idents:
                idents.append(ident)
    lines = []
    for base in BASES:
        lines += [f"## {base}", "", "| 作業 | 経路 | " + " | ".join(f"{d['version']} `{d['commit']}`" for d in data) + " |",
                  "| --- | --- | " + " | ".join("---" for _ in data) + " |"]
        for _, task, route in [i for i in idents if i[0] == base]:
            cells = [cell(find(d, base, task, route)) for d in data]
            lines.append(f"| {TASKS[task][0]} | {ROUTE_NAMES[route]} | " + " | ".join(cells) + " |")
        lines.append("")
    return "\n".join(lines)


def find(data, base, task, route):
    return next((r for r in data["results"] if (r["base"], r["task"], r["route"]) == (base, task, route)), None)


def cell(row):
    if row is None:
        return "—"
    if row.get("unavailable"):
        return "経路なし"
    s = summary(row)
    if s is None:
        return "失敗：" + row["runs"][0].get("error", "")[:80]
    seconds = "／".join(f"{x:.2f}" for x in s["seconds"])
    waits = "／".join(f"{x:.2f}" for x in s["waitSeconds"])
    mark = "" if row["ok"] else "（2回が不一致・失敗あり）"
    return f"{s['total']}手（{s['keyboard']}・{s['pointer']}・{s['switches']}）{seconds}秒、待ち{waits}秒{mark}"


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    for name in ("prepare", "run"):
        p = sub.add_parser(name)
        p.add_argument("--binary", required=True, type=Path)
        p.add_argument("--work", required=True, type=Path)
    run_parser = sub.choices["run"]
    run_parser.add_argument("--version", required=True, choices=("main", "baseline"))
    run_parser.add_argument("--commit", default="")
    run_parser.add_argument("--out", required=True, type=Path)
    run_parser.add_argument("--task", action="append", choices=list(TASKS))
    run_parser.add_argument("--base", action="append", choices=list(BASES))
    sub.add_parser("report").add_argument("files", nargs="+", type=Path)
    args = parser.parse_args(argv)
    if args.command == "prepare":
        print(json.dumps(prepare(args.binary, args.work), ensure_ascii=False))
        return 0
    if args.command == "report":
        print(report(args.files))
        return 0
    results = measure(args.binary, args.version, args.work, args.task or list(TASKS), args.base or list(BASES))
    for row in results:
        for r in row["runs"]:
            r.pop("log", None) if "error" in r else None
    out = {"version": args.version, "commit": args.commit, "machine": machine(), "results": results}
    args.out.write_text(json.dumps(out, ensure_ascii=False, indent=1), encoding="utf-8")
    return 0 if all(r["ok"] or r.get("unavailable") for r in results) else 1


if __name__ == "__main__":
    sys.exit(main())
