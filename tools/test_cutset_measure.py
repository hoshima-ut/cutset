"""Offline tests for the step measurement: the counting rules and the script runner."""
import unittest

from measure_app import ControlError
from measure_fixtures import PILOT_CAPTIONS, srt
from measure_run import run
from measure_tasks import CAPTION_EDITS, TASKS
from measure_steps import click, drag, ime, key, keys, mark, os_dialog, tally, type_text, wait


class Recorder:
    """A stand-in context that records what a script would send."""

    def __init__(self):
        self.sent, self.ready = [], False

    def key(self, combo):
        self.sent.append(("key", combo))

    def type(self, text):
        self.sent.append(("type", text))

    def click(self, target, count=1):
        self.sent.append(("click", target["id"], count))

    def drag(self, source, destination):
        self.sent.append(("drag", source, destination))

    def resolve(self, target):
        return {"id": target} if isinstance(target, str) else target


class CountingTest(unittest.TestCase):
    def test_counting_rules_of_the_design(self):
        script = [key("Cmd+K"), type_text("abc"), ime("takahasi", "高橋"), click("a"),
                  drag({"x": 0, "y": 0}, {"x": 1, "y": 0}), key("Enter")]
        counts = tally(script)
        # one combination, three letters, eight romaji + one conversion + one commit
        self.assertEqual(counts["keyboard"], 1 + 3 + 10 + 1)
        self.assertEqual(counts["pointer"], 2)
        # keyboard → pointer → keyboard
        self.assertEqual(counts["switches"], 2)
        self.assertEqual(counts["total"], counts["inputs"] + counts["switches"])

    def test_waits_and_marks_count_no_input_and_do_not_break_a_run_of_one_device(self):
        script = [key("Enter"), wait("opened", lambda ctx: True), key("Space"), mark("x")]
        self.assertEqual(tally(script), tally([key("Enter"), key("Space")]))
        self.assertEqual(tally(script)["switches"], 0)

    def test_dialog_stand_ins_are_counted_and_flagged(self):
        keyboard, pointer = os_dialog("keys", None, "open"), os_dialog("screen", None, "open")
        self.assertEqual(tally([keyboard])["keyboard"], 4)
        self.assertEqual(tally([pointer])["pointer"], 2)
        self.assertEqual(tally([key("Cmd+I"), pointer])["standIns"], 1)

    def test_invalid_steps_are_refused(self):
        with self.assertRaises(ValueError):
            type_text("")
        with self.assertRaises(ValueError):
            ime("", "x")

    def test_repeated_keys_count_each_press(self):
        recorder = Recorder()
        row = keys("Shift+Left", 5)
        row["drive"](recorder)
        self.assertEqual(row["count"], 5)
        self.assertEqual(len(recorder.sent), 5)


class FakeApp:
    client = None


class RunTest(unittest.TestCase):
    def context(self):
        recorder = Recorder()
        recorder.app = FakeApp()
        return recorder

    def test_same_script_gives_the_same_counts_twice(self):
        def script():
            return [key("Down"), keys("Shift+Left", 5), key("W"), click("tools.Ripple")]
        first, second = (run(self.context(), script()) for _ in range(2))
        for field in ("keyboard", "pointer", "switches", "total"):
            self.assertEqual(first[field], second[field])

    def test_steps_before_the_mark_are_setup(self):
        result = run(self.context(), [key("Escape"), mark("start"), key("Enter")])
        self.assertEqual(result["inputs"], 1)

    def test_a_wait_that_never_holds_fails_instead_of_passing(self):
        with self.assertRaises(ControlError):
            run(self.context(), [key("Enter"), wait("never", lambda ctx: False, timeout=0.05)])

    def test_a_wait_counts_as_waiting_time(self):
        state = {"n": 0}

        def ready(ctx):
            state["n"] += 1
            return state["n"] > 3
        result = run(self.context(), [key("Enter"), wait("ready", ready)])
        self.assertGreater(result["waitSeconds"], 0)
        self.assertGreaterEqual(result["seconds"], result["waitSeconds"])


class TaskScriptTest(unittest.TestCase):
    def scripts(self):
        for task, (_, _, script_for, _) in TASKS.items():
            for version in ("main", "baseline"):
                for route in ("keys", "screen"):
                    yield task, version, route, script_for(version, route)

    def test_every_script_ends_on_its_end_condition(self):
        for task, version, route, script in self.scripts():
            if script is not None:
                with self.subTest(task=task, version=version, route=route):
                    self.assertEqual(script[-1]["kind"], "wait")
                    self.assertGreater(tally(script)["inputs"], 0)

    def test_a_script_counts_the_same_each_time_it_is_built(self):
        for task, version, route, script in self.scripts():
            if script is not None:
                again = TASKS[task][2](version, route)
                self.assertEqual(tally(script), tally(again), (task, version, route))

    def test_the_caption_task_types_each_reading_with_its_conversions(self):
        script = TASKS["captions"][2]("main", "screen")
        typed = sum(row["count"] for row in script if row["kind"] == "ime")
        self.assertEqual(typed, sum(len(r) + c + 1 for r, c, _ in CAPTION_EDITS))

    def test_new_routes_do_not_count_more_than_before(self):
        """The shortest route at main is never longer than before (a regression guard)."""
        for task, (_, _, script_for, _) in TASKS.items():
            totals = {v: [tally(s)["total"] for s in (script_for(v, r) for r in ("keys", "screen")) if s]
                      for v in ("main", "baseline")}
            self.assertLessEqual(min(totals["main"]), min(totals["baseline"]), task)


class FixtureTest(unittest.TestCase):
    def test_caption_file_lists_five_captions_in_time_order(self):
        text = srt(PILOT_CAPTIONS)
        blocks = [b for b in text.split("\n\n") if b.strip()]
        self.assertEqual(len(blocks), 5)
        starts = [b.splitlines()[1].split(" --> ")[0] for b in blocks]
        self.assertEqual(starts, sorted(starts))
        self.assertIn("00:00:50,000 --> 00:00:52,000\n高橋選手", text)


if __name__ == "__main__":
    unittest.main()
