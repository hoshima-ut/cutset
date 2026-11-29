"""The seven tasks of docs/architecture/editor-ux.md 評価のしかた 2 as scripts.

Each task has a `setup` (not timed: puts the app in the task's starting state), a `script` per
version ("main" or "baseline") and route ("keys": the shortest, knowing the keys; "screen": only
what the screen shows), and the end condition as the script's last wait. A route a version does
not have returns `None` with the reason in `UNAVAILABLE`.

Steps the control channel cannot perform are stand-ins: they are counted as the person's input
and run the command that input runs (see `measure_steps.os_dialog` and `standin`).
"""

from pathlib import Path
import shutil
import time

from measure_app import ControlError
from measure_run import launch
from measure_steps import KEYBOARD, POINTER, click, ime, key, keys, mark, os_dialog, step, wait

FIRST_FRAME = "再生が始まり最初のコマが出る"
# The five replacements of the caption task, in time order of the captions they replace:
# (romaji a person types, conversions until the wanted candidate, committed text)
CAPTION_EDITS = [("shuzai", 1, "取材"), ("renshuugo", 1, "練習後"), ("shiaizenjitsu", 1, "試合前日"),
                 ("takahashisenshu", 3, "髙橋選手"), ("kongonomokuhyou", 1, "今後の目標")]


def standin(device, count, label, action):
    """Input the control channel cannot replay (a drag in the live app, a native menu): counted
    as `count` inputs on `device`; `action(ctx)` runs the command the input runs."""
    return step("standin", device, count, label + "（代行）", action, standIn=True)


def mode_is(name):
    return lambda ctx: ctx.inspect()["ui"]["mode"] == name


def opened(ctx):
    state = ctx.inspect()
    return state["ui"]["mode"] == "Edit" and state["activeSequence"] is not None


def first_frame(ctx):
    playback = ctx.inspect()["playback"]
    return playback["playing"] and playback["shown"] >= 1


def stop_playback(ctx):
    ctx.client.call("ui.playback", {"action": "stop"})


def open_project(ctx, path, mode="edit"):
    ctx.execute("file.open", {"path": str(path)})
    if mode == "import":
        # leave it as the last project and close it: Home selects it, Return opens it again
        ctx.execute("file.closeProject", {"force": True})
        ctx.execute("mode.import")
    else:
        ctx.client.call("ui.set", {"mode": mode})


def fresh_copy(ctx, name):
    """A new copy of a base project for this run, so every run starts from the same file."""
    source = ctx.values["projects"] / f"{name}.fcproj"
    target = ctx.values["runs"] / f"{name}-{ctx.values['run']}.fcproj"
    shutil.copyfile(source, target)
    return target


def v1(ctx):
    return ctx.execute("sequence.inspect")["video"][0]["items"]


# 1. 前回の続きを再生する ---------------------------------------------------------------------

def resume_setup(ctx, base):
    path = fresh_copy(ctx, base)
    ctx.values["project"] = path
    open_project(ctx, path, "import")


def resume_script(version, route, cold):
    start = [launch()] if cold else [mark("起動済みのアプリのホームで前回の案件が選ばれている")]
    home = [wait("ホームが出る", mode_is("Import"))] if cold else []
    if route == "keys":
        body = [key("Enter", "前回の案件を開く"), wait("編集画面", opened), key("Space", "再生")]
    else:
        body = [click("home.open", "「開く」"), wait("編集画面", opened),
                click("program.transport.playback.toggle", "再生ボタン")]
    return start + home + body + [wait(FIRST_FRAME, first_frame)]


# 2. PremiereのXMLを開いて続きを再生する ------------------------------------------------------

def xml_setup(ctx, base):
    ctx.execute("file.newProject", {"name": "xml-start"})
    ctx.execute("mode.import")
    ctx.values["xml"] = ctx.values["projects"] / f"{base}.xml"


def xml_import(edit):
    def action(ctx):
        ctx.execute("file.import", {"paths": [str(ctx.values["xml"])]})
        if edit:
            ctx.client.call("ui.set", {"mode": "edit"})
    return action


def to_editor(version):
    """Home to the editor: Escape returns to the open project (#26); before it, only the header's
    Edit tab did."""
    if version == "main":
        return key("Escape", "編集画面へ")
    return click("header.mode.edit", "見出しの「編集」")


def xml_script(version, route):
    play = [wait("シーケンスが開く", lambda ctx: ctx.inspect()["activeSequence"] is not None)]
    if route == "keys":
        return [standin(KEYBOARD, 1, "Cmd+I 読み込みを開く", lambda ctx: None),
                os_dialog("keys", xml_import(False), "XMLを選ぶ")] + play + [
            to_editor(version), wait("編集画面", opened), key("Space", "再生"), wait(FIRST_FRAME, first_frame)]
    return [standin(POINTER, 1, "ホームの「素材を読み込む」", lambda ctx: None),
            os_dialog("screen", xml_import(True), "XMLを選ぶ")] + play + [
        wait("編集画面", opened), click("program.transport.playback.toggle", "再生ボタン"), wait(FIRST_FRAME, first_frame)]


# 3. 素材を読み込んで最初のカットをする -------------------------------------------------------

def first_cut_setup(ctx, base):
    ctx.execute("file.newProject", {"name": "first-cut"})
    ctx.execute("mode.import")
    ctx.values["shot"] = ctx.values["media"] / "pilot" / "shot-1.mov"


def import_shot(ctx):
    ctx.values["item"] = ctx.execute("file.import", {"paths": [str(ctx.values["shot"])]})["items"][0]
    ctx.client.call("ui.set", {"mode": "edit"})


def drop_on_timeline(ctx):
    ctx.execute("file.newSequence", {"fromItems": [ctx.values["item"]]})


def ruler_at(seconds):
    def point(ctx):
        rect = next(e for e in ctx.elements("timeline.ruler") if e["id"] == "timeline.ruler")["rect"]
        view = ctx.inspect()["ui"]["timeline"]
        return {"x": rect[0] + seconds * view["pps"] - view.get("scroll", 0.0), "y": rect[1] + rect[3] / 2}
    return point


def two_clips(ctx):
    return ctx.inspect()["activeSequence"] is not None and len(v1(ctx)) == 2


def first_cut_script(version, route):
    steps = [standin(POINTER, 1, "ホームの「素材を読み込む」", lambda ctx: None),
             os_dialog("screen", import_shot, "素材を選ぶ"),
             wait("素材が一覧に入る", lambda ctx: "item" in ctx.values),
             standin(POINTER, 1, "素材を空のタイムラインへドラッグ", drop_on_timeline),
             wait("シーケンスができる", lambda ctx: ctx.inspect()["activeSequence"] is not None),
             click(ruler_at(5.0), "ルーラーの5秒をクリック")]
    if route == "keys":
        steps.append(key("Cmd+K", "分割"))
    elif version == "main":
        steps.append(click("timeline.split", "「分割 ⌘K」ボタン"))
    else:
        steps += [click("tools.Razor", "レーザーツール"), click(clip_at(5.0), "クリップの5秒をクリック")]
    return steps + [wait("最初の分割", two_clips)]


def clip_at(seconds):
    def point(ctx):
        clip = v1(ctx)[0]["clip"]
        body = ctx.client.call("ui.timeline.locate", {"clip": clip})
        ruler = ruler_at(seconds)(ctx)
        return {"x": ruler["x"], "y": body["y"]}
    return point


# 4. リップルトリムで尺を1秒詰める -------------------------------------------------------------

def ripple_setup(ctx, base):
    path = fresh_copy(ctx, base)
    open_project(ctx, path)
    first = v1(ctx)[0]
    ctx.values["clip"], ctx.values["end"] = first["clip"], first["endFrame"]
    ctx.client.call("ui.set", {"focused": "Timeline"})
    ctx.execute("playhead.set", {"frame": 0})


def ripple_by_drag(ctx):
    ctx.execute("trim.selectEditPoint", {"clip": ctx.values["clip"], "edge": "out", "kind": "ripple"})
    ctx.execute("trim.nudge", {"frames": -25})
    ctx.execute("trim.clear")


def trimmed(ctx):
    items = v1(ctx)
    return items[0]["endFrame"] == ctx.values["end"] - 25 and items[1]["startFrame"] == ctx.values["end"] - 25


def ripple_script(version, route):
    if route == "keys":
        return [key("Down", "次の編集点へ"), keys("Shift+Left", 5, "5フレーム戻る ×5（1秒）"),
                key("W", "次の編集点まで詰める"), wait("確定", trimmed)]
    return [click("tools.Ripple", "リップル編集ツール"),
            standin(POINTER, 1, "編集点を1秒左へドラッグ", ripple_by_drag), wait("確定", trimmed)]


# 5. テロップ5枚の文言を差し替える -------------------------------------------------------------

def captions(ctx):
    rows = ctx.execute("captions.list")["tracks"][0]["captions"]
    return sorted(rows, key=lambda row: row["start"])


def captions_setup(ctx, base):
    path = fresh_copy(ctx, base)
    open_project(ctx, path)
    # the whole sequence in view, so each caption can be clicked
    ctx.client.call("ui.set", {"timeline": {"fit": True}})
    ctx.values["captions"] = [row["id"] for row in captions(ctx)]


def caption(n):
    return lambda ctx: f"timeline.caption.{ctx.values['captions'][n]}"


def replaced(ctx):
    return [row["text"] for row in captions(ctx)] == [text for _, _, text in CAPTION_EDITS]


def captions_script(version, route):
    steps = []
    for n, (reading, conversions, text) in enumerate(CAPTION_EDITS):
        if n > 0 and version == "main" and route == "keys":
            # Tab keeps the text and selects the next caption's whole text (#45); the screen does
            # not show it, so the screen route still picks each caption
            steps += [key("Tab", f"{n + 1}枚目へ"), ime(reading, text, conversions)]
            continue
        steps += [click(caption(n), f"{n + 1}枚目を選ぶ"), click("properties.caption.text", "文言の欄"),
                  key("Cmd+A", "全選択"), ime(reading, text, conversions)]
    return steps + [click("timeline.ruler", "欄の外をクリックして確定"), wait("5枚目の確定", replaced)]


# 6. 共有ボリュームが外れた状態で開いて再接続する ------------------------------------------------

def relink_setup(ctx, base):
    path = fresh_copy(ctx, base)
    ctx.values["project"] = path
    open_project(ctx, path, "import")
    volume = ctx.values["media"]
    away = volume.with_name(volume.name + "-remounted")
    volume.rename(away)
    ctx.values["remounted"] = away


def relink_teardown(ctx):
    away = ctx.values.pop("remounted", None)
    if away is not None and away.exists():
        away.rename(ctx.values["media"])


def locate_first(ctx):
    rows = [row for row in ctx.execute("media.status") if row["status"] != "online"]
    old = Path(rows[0]["path"])
    relative = old.relative_to(ctx.values["media"])
    ctx.execute("media.relink", {"item": rows[0]["item"], "path": str(ctx.values["remounted"] / relative)})


def all_online(ctx):
    return all(row["status"] == "online" for row in ctx.execute("media.status"))


def relink_script(version, route):
    start = [key("Enter", "選んだ案件を開く")] if route == "keys" else [click("home.open", "「開く」")]
    return start + [wait("メディアをリンクの窓", lambda ctx: ctx.has("linkMedia.locate")),
                    # the button opens the native file panel, which the control channel cannot answer
                    standin(POINTER, 1, "「場所を指定…」", lambda ctx: None),
                    os_dialog("screen", locate_first, "最初の素材を選ぶ"),
                    wait("全素材がオンライン", all_online, timeout=900.0)]


# 7. 音声仕上げ用のAAFとガイド映像を書き出す --------------------------------------------------

def export_setup(ctx, base):
    # an export still running (the previous run's guide video, cancelled) holds the Export button
    deadline = time.monotonic() + 120
    while any(not job.get("finished") for job in ctx.execute("jobs.list")):
        if time.monotonic() > deadline:
            raise RuntimeError("an earlier export did not stop")
        time.sleep(0.2)
    path = fresh_copy(ctx, base)
    open_project(ctx, path)
    folder = ctx.values["runs"] / f"audio-finishing-{ctx.values['run']}"
    folder.mkdir(parents=True, exist_ok=True)
    ctx.values["folder"] = folder
    # the settings from last time (the first export of a project asks for a folder); before
    # #35 there was no such setting
    if ctx.values.get("version") == "main":
        ctx.execute("prefs.set", {"key": "handoff.audioFinishing.folder", "value": str(folder)})
    ctx.values["jobs"] = max((job["id"] for job in ctx.execute("jobs.list")), default=0)


def export_started(ctx):
    """The AAF is written and the guide video's export has started (a job, or the AAF's own
    video mixdown file)."""
    written = [p.suffix for p in ctx.values["folder"].iterdir()]
    guide = any(job["id"] > ctx.values["jobs"] for job in ctx.execute("jobs.list")) or len(written) > 1
    return ".aaf" in written and guide


def cancel_jobs(ctx):
    for job in ctx.execute("jobs.list"):
        if not job.get("finished"):
            ctx.execute("jobs.cancel", {"job": job["id"]})


def open_aaf_settings(ctx):
    ctx.client.call("ui.menu.invoke", {"command": "file.exportAaf"})


def export_aaf(ctx):
    """The save panel's answer: the export runs on the UI thread, so a long one outlasts the
    control channel's 60 s reply limit; the end condition then waits for the file."""
    try:
        ctx.execute("file.exportAaf", {"path": str(ctx.values["folder"] / "Interview.aaf"), "mixdownVideo": True})
    except ControlError as error:
        if "timeout" not in str(error):
            raise


def close_aaf_settings(ctx):
    if ctx.has("aafExport.cancel"):
        ctx.click({"id": "aafExport.cancel"})
    cancel_jobs(ctx)


def export_script(version, route):
    if version == "baseline":
        # File ▸ Export ▸ AAF… (the macOS menu bar), the guide video as the AAF's video mixdown, OK
        # and the save panel. No key reaches it, so there is no shorter route.
        if route == "keys":
            return None
        return [standin(POINTER, 2, "メニュー「ファイル」→「書き出し ▸ AAF…」", open_aaf_settings),
                wait("AAFの設定", lambda ctx: ctx.has("aafExport.ok")),
                click("aafExport.mixdownVideo", "「ビデオをミックスダウン」"),
                standin(POINTER, 1, "「OK」", lambda ctx: None),
                os_dialog("screen", export_aaf, "保存先を決める"),
                wait("書き出しの開始", export_started, timeout=1800.0)]
    opening = key("Cmd+M", "書き出しを開く") if route == "keys" else click("header.mode.export", "「書き出し」")
    return [opening, wait("書き出し画面", mode_is("Export")),
            wait("書き出し先の一覧", lambda ctx: ctx.has("export.destination.audioFinishing")),
            click("export.destination.audioFinishing", "「音声仕上げ用（AAF＋ガイド映像）」"),
            click("export.button", "「書き出し」"), wait("書き出しの開始", export_started)]


TASKS = {
    "resume-launch": ("前回の続きを再生する（アプリの起動から・温まった起動）", None, lambda v, r: resume_script(v, r, True), stop_playback),
    "resume-home": ("前回の続きを再生する（起動済みのアプリのホームから）", resume_setup, lambda v, r: resume_script(v, r, False), stop_playback),
    "xml": ("PremiereのXMLを開いて続きを再生する", xml_setup, xml_script, stop_playback),
    "first-cut": ("素材を読み込んで最初のカットをする", first_cut_setup, first_cut_script, None),
    "ripple": ("リップルトリムで尺を1秒詰める", ripple_setup, ripple_script, None),
    "captions": ("テロップ5枚の文言を差し替える", captions_setup, captions_script, None),
    "relink": ("共有ボリュームが外れた状態で開いて再接続する", relink_setup, relink_script, relink_teardown),
    "export": ("音声仕上げ用のAAFとガイド映像を書き出す", export_setup, export_script, close_aaf_settings),
}
