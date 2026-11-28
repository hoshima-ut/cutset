"""Offline tests for the handoff record validator (UX-15), using synthetic records."""
import csv
from pathlib import Path
import tempfile
import unittest

from handoff_records import (CUTSET_TO_PREMIERE, PREMIERE_TO_CUTSET, RECORDS, element_keys, header,
                             validate_directory)

DIRECTIONS = (CUTSET_TO_PREMIERE, PREMIERE_TO_CUTSET)
SHA = "0" * 64


def rows_for(case, direction, day):
    """One complete, valid record set: every listed key judged, the skeleton unchanged."""
    keys = sorted(element_keys())
    base = dict(direction=direction, route="fcp7-xml", base_case=case, input_sha256=SHA, output_sha256=SHA,
                cutset_revision="88e913d1 clean", premiere_environment="25.0 (build 1) macOS ja-JP",
                location="Sequence 1 / V1 / 1", expected="作成票どおり", observed="作成票どおり",
                judgement="そのまま", fix_description="", fix_minutes="", listed_before_export="出ない",
                reported_after_import="出ない", trouble_level="1", evidence_path="plan/handoff/shot.png",
                recorder="受け手の編集者", date=f"2026-12-{day:02d}")
    rows = []
    for number, key in enumerate(keys, start=1):
        rows.append(dict(base, record_id=f"HO-202612{day:02d}-{number:02d}", category=element_keys()[key],
                         element_key=key))
    return rows


def write(directory, case, direction, day, rows, columns=None):
    name = f"2026-12-{day:02d}-{direction}-{case}.csv"
    with (directory / name).open("w", encoding="utf-8", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=columns or header())
        writer.writeheader()
        writer.writerows(rows)


class HandoffRecordsTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = Path(tmp.name)

    def write_complete(self, change=None):
        """Records for both base cases in both directions; `change` may edit one set's rows."""
        day = 1
        for case in ("A", "B"):
            for direction in DIRECTIONS:
                rows = rows_for(case, direction, day)
                if change and (case, direction) == ("A", PREMIERE_TO_CUTSET):
                    rows = change(rows)
                write(self.dir, case, direction, day, rows)
                day += 1

    def replace(self, key, **fields):
        return lambda rows: [dict(row, **fields) if row["element_key"] == key else row for row in rows]

    def assert_invalid(self):
        report = validate_directory(self.dir)
        self.assertFalse(report.valid)
        self.assertTrue(report.errors)
        return report

    def test_complete_set_passes_and_is_summarised(self):
        self.write_complete()
        report = validate_directory(self.dir)
        self.assertTrue(report.valid, report.errors)
        self.assertEqual(len(report.files), 4)
        self.assertTrue(all(summary.rows >= len(element_keys()) for summary in report.files))

    def test_no_record_files_is_valid_but_says_so(self):
        (self.dir / "TEMPLATE.csv").write_text(",".join(header()) + "\n", encoding="utf-8")
        report = validate_directory(self.dir)
        self.assertTrue(report.valid)
        self.assertFalse(report.files)

    def test_repository_records_are_valid(self):
        report = validate_directory(RECORDS)
        self.assertTrue(report.valid, report.errors)

    def test_missing_skeleton_key_fails(self):
        self.write_complete(lambda rows: [row for row in rows if row["element_key"] != "skeleton.cut"])
        self.assertTrue(any("skeleton.cut" in error for error in self.assert_invalid().errors))

    def test_skeleton_not_unchanged_fails(self):
        self.write_complete(self.replace("skeleton.start_tc", judgement="値違い", listed_before_export="対象外",
                                         reported_after_import="出た", trouble_level="3"))
        self.assert_invalid()

    def test_unconfirmed_fails(self):
        self.write_complete(self.replace("audio.fade", judgement="未確認"))
        self.assert_invalid()

    def test_missing_not_reported_fails(self):
        missing = dict(judgement="欠落", listed_before_export="対象外", trouble_level="3")
        self.write_complete(self.replace("text.title", reported_after_import="出た", **missing))
        self.assertTrue(validate_directory(self.dir).valid)
        self.write_complete(self.replace("text.title", reported_after_import="出ない", **missing))
        self.assert_invalid()

    def test_fix_needs_minutes(self):
        fixed = dict(judgement="手直し", fix_description="フェードを付け直す", trouble_level="2")
        self.write_complete(self.replace("audio.fade", fix_minutes="4", **fixed))
        self.assertTrue(validate_directory(self.dir).valid)
        self.write_complete(self.replace("audio.fade", fix_minutes="", **fixed))
        self.assert_invalid()

    def test_bad_header_fails(self):
        columns = [name for name in header() if name != "trouble_level"]
        rows = [{k: v for k, v in row.items() if k in columns} for row in rows_for("A", CUTSET_TO_PREMIERE, 1)]
        write(self.dir, "A", CUTSET_TO_PREMIERE, 1, rows, columns)
        self.assert_invalid()

    def test_unknown_element_key_fails(self):
        self.write_complete(self.replace("edit.vfr", element_key="edit.unknown"))
        self.assertTrue(any("edit.unknown" in error for error in self.assert_invalid().errors))

    def test_one_direction_only_fails(self):
        write(self.dir, "A", CUTSET_TO_PREMIERE, 1, rows_for("A", CUTSET_TO_PREMIERE, 1))
        self.assert_invalid()

    def test_bad_trouble_level_fails(self):
        self.write_complete(self.replace("organize.bin", trouble_level="4"))
        self.assert_invalid()

    def test_partner_origin_keys_are_accepted(self):
        def add_origin(rows):
            extra = dict(rows[-1], record_id=rows[-1]["record_id"][:-2] + "99", category="相手側由来",
                         element_key="origin.multicam", judgement="欠落", listed_before_export="対象外",
                         reported_after_import="出た", trouble_level="3")
            return [*rows, extra]
        self.write_complete(add_origin)
        self.assertTrue(validate_directory(self.dir).valid)


if __name__ == "__main__":
    unittest.main()
