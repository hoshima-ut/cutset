#!/usr/bin/env python3
"""Check the UX-15 handoff records in docs/verification/handoff/ for completeness and consistency.

The records are written by people. This check only shows that they are complete and agree with the
format and the acceptance rules; it does not show that the other editing application opened anything.
"""
import csv
from dataclasses import dataclass
from datetime import date
from functools import lru_cache
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
RECORDS = ROOT / "docs/verification/handoff"
TEMPLATE = RECORDS / "TEMPLATE.csv"
REQUIREMENTS = ROOT / "docs/specs/workflow/編集ソフト間の引き継ぎ/requirements.md"

CUTSET_TO_PREMIERE = "cutset-to-premiere"
PREMIERE_TO_CUTSET = "premiere-to-cutset"
DIRECTIONS = (CUTSET_TO_PREMIERE, PREMIERE_TO_CUTSET)
ROUTES = ("fcp7-xml", "prproj")
JUDGEMENTS = ("そのまま", "値違い", "手直し", "欠落", "未確認")
TROUBLE_LEVELS = ("1", "2", "3")
SHOWN, NOT_SHOWN, NOT_APPLICABLE = "出た", "出ない", "対象外"
SHOWN_VALUES = (SHOWN, NOT_SHOWN, NOT_APPLICABLE)
# Which list a direction cannot produce: Cutset makes the export list and the import report.
OPTIONAL_LIST = {CUTSET_TO_PREMIERE: "reported_after_import", PREMIERE_TO_CUTSET: "listed_before_export"}
SKELETON = "skeleton."
ORIGIN_CATEGORY = "相手側由来"
ORIGIN_KEY = re.compile(r"origin\.[a-z][a-z0-9_]*\Z")
TABLE_KEY = re.compile(r"`([a-z]+\.[a-z][a-z0-9_]*)`")
RECORD_ID = re.compile(r"HO-(\d{8})-\d{2,}\Z")
SHA256 = re.compile(r"[0-9a-f]{64}\Z")
FILE_NAME = re.compile(r"(\d{4}-\d{2}-\d{2})-(" + "|".join(DIRECTIONS) + r")-([A-Za-z0-9_]+)\.csv\Z")
# Fields that describe one run and must be the same on every row of a file.
RUN_FIELDS = ("direction", "route", "base_case", "input_sha256", "output_sha256", "cutset_revision",
              "premiere_environment")
REQUIRED = ("record_id", *RUN_FIELDS, "category", "element_key", "location", "expected", "observed",
            "judgement", "listed_before_export", "reported_after_import", "trouble_level",
            "evidence_path", "recorder", "date")


@dataclass(frozen=True)
class FileSummary:
    name: str
    base_case: str
    direction: str
    rows: int
    judgements: tuple
    fix_minutes: int


@dataclass(frozen=True)
class Report:
    files: tuple
    errors: tuple

    @property
    def valid(self):
        return not self.errors


@lru_cache(maxsize=None)
def header(template=TEMPLATE):
    """The column names, in order, from the template's header row."""
    with Path(template).open(encoding="utf-8-sig", newline="") as handle:
        return tuple(next(csv.reader(handle), ()))


@lru_cache(maxsize=None)
def element_keys(requirements=REQUIREMENTS):
    """Map each element key listed in the requirements' element table to its category."""
    text = Path(requirements).read_text(encoding="utf-8")
    _, found, table = text.partition("要素一覧")
    keys = {}
    for line in table.splitlines() if found else ():
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if line.startswith("|") and len(cells) == 2:
            keys.update({key: cells[0] for key in TABLE_KEY.findall(cells[1])})
    if not any(key.startswith(SKELETON) for key in keys):
        raise ValueError(f"{requirements}: no skeleton element keys in the element table")
    return keys


def category_of(key):
    """The category a key belongs to, or None for a key the specification does not list."""
    return ORIGIN_CATEGORY if ORIGIN_KEY.fullmatch(key) else element_keys().get(key)


def check_lists(row):
    """欠落 and 値違い must appear in every list the direction produces."""
    if row["judgement"] not in ("欠落", "値違い"):
        return []
    optional = OPTIONAL_LIST.get(row["direction"])
    return [f"{row['judgement']} must be shown in {column}" for column in OPTIONAL_LIST.values()
            if row[column] != SHOWN and not (column == optional and row[column] == NOT_APPLICABLE)]


def check_row(row):
    """Messages for one record row; an empty list means the row is consistent."""
    errors = [f"empty {name}" for name in REQUIRED if not row[name]]
    found = RECORD_ID.fullmatch(row["record_id"])
    try:
        day = date.fromisoformat(row["date"])
        if found and found[1] != day.strftime("%Y%m%d"):
            errors.append("record_id date differs from date")
    except ValueError:
        errors.append(f"invalid date {row['date']!r}")
    errors += [] if found else [f"invalid record_id {row['record_id']!r}"]
    errors += [] if row["direction"] in DIRECTIONS else [f"unknown direction {row['direction']!r}"]
    errors += [] if row["route"] in ROUTES else [f"unknown route {row['route']!r}"]
    errors += [f"invalid {name}" for name in ("input_sha256", "output_sha256") if not SHA256.fullmatch(row[name])]
    category = category_of(row["element_key"])
    if category is None:
        errors.append(f"unknown element key {row['element_key']!r}")
    elif category != row["category"]:
        errors.append(f"{row['element_key']} belongs to {category}, not {row['category']!r}")
    errors += check_judgement(row)
    path = row["evidence_path"]
    if path.startswith(("/", "~")) or ".." in Path(path).parts or "\\" in path:
        errors.append(f"evidence_path must be relative inside the repository: {path!r}")
    return errors


def check_judgement(row):
    judgement = row["judgement"]
    if judgement not in JUDGEMENTS:
        return [f"unknown judgement {judgement!r}"]
    errors = ["未確認 must be resolved before judging"] if judgement == "未確認" else []
    errors += [] if row["trouble_level"] in TROUBLE_LEVELS else [f"invalid trouble_level {row['trouble_level']!r}"]
    errors += [f"invalid {name}" for name in OPTIONAL_LIST.values() if row[name] not in SHOWN_VALUES]
    if judgement == "手直し" and not (row["fix_description"] and row["fix_minutes"].isdigit()
                                     and int(row["fix_minutes"]) > 0):
        errors.append("手直し needs fix_description and a positive whole number of fix_minutes")
    if row["element_key"].startswith(SKELETON) and judgement != "そのまま":
        errors.append(f"skeleton element {row['element_key']} must be そのまま")
    return errors + check_lists(row)


def read_file(path, columns):
    """Rows of one record file, or an error message when its header differs from the template."""
    with path.open(encoding="utf-8-sig", newline="") as handle:
        reader = csv.reader(handle)
        found = tuple(next(reader, ()))
        if found != columns:
            missing, extra = set(columns) - set(found), set(found) - set(columns)
            return [], [f"header differs from TEMPLATE.csv (missing {sorted(missing)}, extra {sorted(extra)})"]
        rows, errors = [], []
        for number, values in enumerate(reader, start=2):
            if len(values) != len(columns):
                errors.append(f"line {number}: expected {len(columns)} fields, found {len(values)}")
            elif any(value.strip() for value in values):
                rows.append((number, dict(zip(columns, (value.strip() for value in values)))))
        return rows, errors


def check_file(path, columns):
    """Errors and a summary for one record file."""
    rows, errors = read_file(path, columns)
    named = FILE_NAME.fullmatch(path.name)
    if not named:
        errors.append("file name must be <YYYY-MM-DD>-<direction>-<base case>.csv")
    if not rows and not errors:
        errors.append("no records")
    for number, row in rows:
        errors += [f"line {number}: {message}" for message in check_row(row)]
    for field in RUN_FIELDS:
        values = {row[field] for _, row in rows}
        errors += [f"{field} differs between rows: {sorted(values)}"] if len(values) > 1 else []
    first = rows[0][1] if rows else dict.fromkeys(columns, "")
    if named and rows and (named[2], named[3]) != (first["direction"], first["base_case"]):
        errors.append("file name direction or base case differs from the rows")
    judgements = tuple((name, sum(row["judgement"] == name for _, row in rows)) for name in JUDGEMENTS)
    minutes = sum(int(row["fix_minutes"]) for _, row in rows if row["fix_minutes"].isdigit())
    summary = FileSummary(path.name, first["base_case"], first["direction"], len(rows), judgements, minutes)
    return summary, [f"{path.name}: {message}" for message in errors], [row for _, row in rows]


def check_sets(rows):
    """Each base case needs both directions, and each record set every listed element key."""
    sets = {}
    for row in rows:
        key = (row["base_case"], row["direction"])
        sets[key] = sets.get(key, frozenset()) | {row["element_key"]}
    errors = []
    for case in sorted({case for case, _ in sets}):
        errors += [f"base case {case}: no {direction} records" for direction in DIRECTIONS
                   if (case, direction) not in sets]
    for (case, direction), keys in sorted(sets.items()):
        missing = sorted(set(element_keys()) - keys)
        errors += [f"base case {case} {direction}: no judgement for {', '.join(missing)}"] if missing else []
    return errors


def validate_directory(directory=RECORDS, template=TEMPLATE):
    """Validate every record file in `directory` (TEMPLATE.csv excluded) against `template`."""
    columns = header(template)
    summaries, errors, rows = [], [], []
    for path in sorted(Path(directory).glob("*.csv")):
        if path.name == Path(template).name:
            continue
        summary, file_errors, file_rows = check_file(path, columns)
        summaries.append(summary)
        errors += file_errors
        rows += file_rows
    ids = [row["record_id"] for row in rows]
    errors += [f"duplicate record_id {ident}" for ident in sorted({i for i in ids if ids.count(i) > 1})]
    return Report(tuple(summaries), tuple(errors + check_sets(rows)))


def describe(summary):
    counts = "、".join(f"{name} {count}" for name, count in summary.judgements if count)
    return (f"{summary.name}: 基準案件 {summary.base_case} {summary.direction}、{summary.rows} 行（{counts}）、"
            f"手直し合計 {summary.fix_minutes} 分")


def main(argv=None):
    args = sys.argv[1:] if argv is None else argv
    if len(args) > 1:
        print("usage: handoff_records.py [records directory]", file=sys.stderr)
        return 2
    directory = Path(args[0]) if args else RECORDS
    try:
        report = validate_directory(directory)
    except (OSError, ValueError, csv.Error) as exc:
        print(f"handoff records: cannot check {directory}: {exc}", file=sys.stderr)
        return 1
    if not report.files:
        print(f"handoff records: no record files in {directory} yet")
    for summary in report.files:
        print(describe(summary))
    for error in report.errors:
        print(f"error: {error}", file=sys.stderr)
    if report.files and report.valid:
        print(f"handoff records OK ({len(report.files)} files)")
    return int(not report.valid)


if __name__ == "__main__":
    sys.exit(main())
