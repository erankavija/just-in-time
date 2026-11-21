"""Group the event weight (the Overhead column) of a saved
`perf report --no-children --sort dso,symbol -n --stdio` text file by function family, as shares of
the listed weight. Each symbol joins the first group whose rule matches it.

  group.py REPORT.txt
"""
import re
import sys
from pathlib import Path

# (group, rule over (dso, symbol)); order matters.
GROUPS = [
    ("pairwise path comparison", lambda d, s: re.search(
        r"Path>::_starts_with|parse_next_component_back|DoubleEndedIterator>::next_back"
        r"|Component as core::cmp::PartialEq|redo_record::overlap|Rev<std::path::Components>", s)),
    ("other std::path", lambda d, s: "std::path" in s),
    ("graph, index, readiness", lambda d, s: re.search(
        r"jit::graph::|jit::domain::queries|IssueIndex|readiness|HashMap<&jit::domain::identity::IssueId", s)),
    ("regex compilation and matching", lambda d, s: re.search(r"regex|fancy_regex", s)),
    ("deserialization and serialization", lambda d, s: re.search(
        r"serde|chrono|uuid|from_utf8|format_escaped|skip_to_escape|is_canonical_uuid", s)),
    ("repository image, listing, storage", lambda d, s: re.search(
        r"jit::repository_state|jit::storage|VirtualPath|read_dir|ReadDir|rustix|cap_primitives|cap_std"
        r"|RootRelativePath|validate_listing_name", s)),
    ("allocation, B-tree, hashing", lambda d, s: re.search(
        r"malloc|cfree|realloc|raw_vec|finish_grow|btree|hashbrown|sip::Hasher|RandomState|rust_no_alloc", s)),
    ("unresolved libc.so.6", lambda d, s: d.startswith("libc") and s.startswith("0x")),
    ("unattributed ([unknown])", lambda d, s: d == "[unknown]"),
]
LINE = re.compile(r"\s+([\d.]+)%\s+(\d+)\s+(\S+)\s+\[[.k]\]\s+(.*)$")


def main(path):
    weight = {name: 0.0 for name, _ in GROUPS} | {"other": 0.0}
    samples = 0
    for line in Path(path).read_text().splitlines():
        if not (m := LINE.match(line)):
            continue
        share, dso, symbol = float(m[1]), m[3], m[4].strip()
        samples += int(m[2])
        weight[next((name for name, rule in GROUPS if rule(dso, symbol)), "other")] += share
    total = sum(weight.values())
    print(f"samples\t{samples}\tlisted overhead {total:.2f} %")
    for name, w in weight.items():
        print(f"{name}\t{100 * w / total:.1f} %")


if __name__ == "__main__":
    main(sys.argv[1])
