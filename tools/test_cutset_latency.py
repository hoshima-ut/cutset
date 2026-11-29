"""The latency script's verdict and its control-channel exchange (against a local fake server)."""
import json
import socket
import threading
import unittest

from cutset_latency import CUE_P95, CONTENT_P95, Client, parse, row, settle, verdict


def report(cue_refreshes, content_refreshes, waiting=0):
    part = lambda r: {"count": 0 if r[0] is None else 10, "ms": {}, "refreshes": {"p50": r[0], "p95": r[0], "p99": r[1]},
                      "missed": 0}
    return {"cue": part(cue_refreshes), "content": part(content_refreshes), "unchanged": 0, "timedOut": 0,
            "dropped": 0, "waiting": waiting}


class Verdict(unittest.TestCase):
    def test_within_the_lines_passes_and_beyond_fails(self):
        self.assertEqual(verdict(report((CUE_P95, CUE_P95 + 1), (CONTENT_P95, CONTENT_P95))),
                         {"cue": True, "content": True})
        slow = verdict(report((CUE_P95 + 1, CUE_P95 + 2), (CONTENT_P95 + 1, CONTENT_P95 + 1)))
        self.assertEqual(slow, {"cue": False, "content": False})

    def test_no_samples_or_remote_media_have_no_verdict(self):
        self.assertEqual(verdict(report((None, None), (None, None))), {"cue": None, "content": None})
        self.assertIsNone(verdict(report((1, 1), (1, 1)), media_local=False)["content"])
        self.assertEqual(row("zoom", report((1, 1), (None, None)))["pass"]["content"], None)

    def test_a_gesture_not_reproduced_keeps_figures_without_a_verdict(self):
        r = row("valueDrag", report((1, 1), (1, 1)), reproduced=False)
        self.assertEqual(r["pass"], {"cue": None, "content": None})
        self.assertEqual(r["cue"]["count"], 10)

    def test_reps_are_bounded(self):
        with self.assertRaises(SystemExit):
            parse(["--port", "9910", "--reps", "0"])


class FakeApp(threading.Thread):
    """A control server that answers `perf.latency` and records every request."""

    def __init__(self, waiting):
        super().__init__(daemon=True)
        self.server = socket.create_server(("127.0.0.1", 0))
        self.port = self.server.getsockname()[1]
        self.requests = []
        self.waiting = list(waiting)

    def run(self):
        conn, _ = self.server.accept()
        with conn, conn.makefile("r") as lines:
            for line in lines:
                req = json.loads(line)
                self.requests.append(req)
                w = self.waiting.pop(0) if self.waiting else 0
                conn.sendall(json.dumps({"id": req["id"], "ok": True, "result": report((1, 1), (2, 2), w)}).encode() + b"\n")


class Exchange(unittest.TestCase):
    def test_settle_waits_for_waiting_inputs_then_reads_and_resets(self):
        app = FakeApp([2, 1, 0])
        app.start()
        client = Client(app.port, "t" * 64)
        try:
            settle(client)
        finally:
            client.close()
        app.join(timeout=5)
        methods = [(r["method"], r["params"]) for r in app.requests]
        self.assertEqual(methods[-1], ("perf.latency", {"reset": True}), "the last read clears the report")
        self.assertGreater(len(methods), 2, "it read again while inputs waited")
        self.assertTrue(all(r["token"] == "t" * 64 for r in app.requests), "every request carries the token")


if __name__ == "__main__":
    unittest.main()
