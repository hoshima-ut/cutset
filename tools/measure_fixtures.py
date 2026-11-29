"""Synthetic media and base projects for the step measurement (never committed).

- the 64 s pilot of docs/verification/interview.md: two shots, a locked music track and captions.
  The step measurement's caption file has five captions (the pilot's one and four more) so the
  replace-five-captions task has its five;
- a synthetic 2 h project: 500 media files of 14.4 s placed back to back on V1/A1.

Media is made by ffmpeg in a separate process, the projects by the app over the control channel.
"""

import subprocess

PILOT_GAPS = "between(n,8*48000,10*48000-1)+between(n,20*48000,23*48000-1)+between(n,32*48000,33*48000-1)"
PILOT_CAPTIONS = [(50.0, 52.0, "高橋選手"), (2.0, 4.0, "インタビュー"), (12.0, 14.0, "練習のあと"),
                  (30.0, 32.0, "試合の前日"), (56.0, 58.0, "次の目標")]
LONG_CLIPS, LONG_SECONDS = 500, 14.4


def ffmpeg(*args):
    subprocess.run(["ffmpeg", "-v", "error", "-y", *args], check=True)


def srt_time(seconds):
    whole = int(seconds)
    millis = round((seconds - whole) * 1000)
    return f"{whole // 3600:02d}:{whole // 60 % 60:02d}:{whole % 60:02d},{millis:03d}"


def srt(captions):
    """SubRip text of (start, end, text) rows, in time order."""
    rows = sorted(captions)
    return "".join(f"{n}\n{srt_time(a)} --> {srt_time(b)}\n{text}\n\n" for n, (a, b, text) in enumerate(rows, 1))


def pilot_media(folder):
    """The pilot's shots, music and captions in `folder` (interview.md; five captions)."""
    folder.mkdir(parents=True, exist_ok=True)
    for shot, hz, video in ((1, 440, "format=yuv420p"), (2, 880, "negate,format=yuv420p")):
        target = folder / f"shot-{shot}.mov"
        if not target.exists():
            ffmpeg("-f", "lavfi", "-i", "testsrc=size=320x180:rate=25:duration=64:decimals=2",
                   "-f", "lavfi", "-i", f"aevalsrc=exprs='0.1*sin(2*PI*{hz}*t)*not({PILOT_GAPS})':s=48000:d=64",
                   "-vf", video, "-c:v", "libx264", "-c:a", "pcm_s16le", str(target))
    music = folder / "music.wav"
    if not music.exists():
        ffmpeg("-f", "lavfi", "-i",
               "aevalsrc=exprs='0.02*sin(2*PI*110*t)+0.4*sin(2*PI*1200*t)*between(n,192000,193919)':s=48000:d=60",
               "-c:a", "pcm_s16le", str(music))
    (folder / "captions.srt").write_text(srt(PILOT_CAPTIONS), encoding="utf-8")
    return folder


def long_media(folder, count=LONG_CLIPS, seconds=LONG_SECONDS):
    """`count` small synthetic clips (`clip-001.mov` …), made once and kept."""
    folder.mkdir(parents=True, exist_ok=True)
    paths = []
    for n in range(1, count + 1):
        target = folder / f"clip-{n:03d}.mov"
        if not target.exists():
            ffmpeg("-f", "lavfi", "-i", f"testsrc=size=160x90:rate=25:duration={seconds}",
                   "-f", "lavfi", "-i", f"sine=frequency={200 + n}:sample_rate=48000:duration={seconds}",
                   "-pix_fmt", "yuv420p", "-c:v", "libx264", "-preset", "ultrafast", "-g", "25", "-c:a", "pcm_s16le", str(target))
        paths.append(target)
    return paths


def imported(result):
    return [row if isinstance(row, int) else row.get("id") for row in result.get("items", result.get("imported", []))]


def build_pilot(client, folder, project):
    """The pilot's layout (interview.md 1–2) saved as `project`."""
    client.execute("file.newProject", {"name": "interview-64s"})
    client.execute("file.newSequence", {"name": "Interview", "width": 320, "height": 180, "fps": 25,
                                        "video": 1, "audio": 3})
    names = ["shot-1.mov", "shot-2.mov", "music.wav"]
    items = imported(client.execute("file.import", {"paths": [str(folder / n) for n in names]}))
    if len(items) != 3:
        raise RuntimeError(f"the pilot media did not import: {items}")
    shot1, shot2, music = items
    client.execute("timeline.place", {"item": shot1, "track": "V1", "audioTrack": "A1", "frame": 0,
                                      "sourceIn": {"frame": 0}, "duration": {"frame": 1100}})
    client.execute("timeline.place", {"item": shot2, "track": "V1", "audioTrack": "A2", "frame": 1100,
                                      "sourceIn": {"frame": 1100}, "duration": {"frame": 500}})
    client.execute("timeline.place", {"item": music, "track": "A3", "frame": 0})
    client.execute("timeline.setTrack", {"track": "A3", "locked": True})
    client.execute("captions.import", {"path": str(folder / "captions.srt")})
    client.execute("file.saveAs", {"path": str(project)})
    return project


def build_long(client, paths, project):
    """500 clips back to back on V1/A1 (2 h at 14.4 s each) saved as `project`."""
    client.execute("file.newProject", {"name": "synthetic-2h"})
    client.execute("file.newSequence", {"name": "Long", "width": 160, "height": 90, "fps": 25,
                                        "video": 1, "audio": 1})
    items = imported(client.execute("file.import", {"paths": [str(p) for p in paths]}))
    if len(items) != len(paths):
        raise RuntimeError(f"{len(items)} of {len(paths)} clips imported")
    client.execute("timeline.place", {"items": items, "track": "V1", "audioTrack": "A1", "frame": 0})
    client.execute("file.saveAs", {"path": str(project)})
    return project
