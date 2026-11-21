"""Fixture manifests from the cost-slope harness's own generator (`manifest()` in
scripts/benchmark-cost-slope.py) over a shape declared in dev/benchmarks/cost-slope/baseline.json.

  fixture.py manifest SHAPE N [K]   batch-create manifest; K sets the hub's dependent count
                                    (the shape's `spokes` becomes K / N; K = 0 drops the hub)
  fixture.py edges SHAPE N          N, width, record count and edge count of the manifest
  fixture.py dependents MANIFEST KEY  records in MANIFEST that depend on KEY
"""
import importlib.util
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[4]


def harness():
    spec = importlib.util.spec_from_file_location("cost_slope", ROOT / "scripts/benchmark-cost-slope.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def build(shape_name, n, k=None):
    cs = harness()
    shape = dict(json.loads((ROOT / "dev/benchmarks/cost-slope/baseline.json").read_text())["shapes"][shape_name])
    if k is not None:
        shape["spokes"] = k / n
    width = cs.shape_width(shape, n)
    return width, cs.manifest(shape, n, width)


def main(argv):
    if argv[0] == "manifest":
        _, records = build(argv[1], int(argv[2]), int(argv[3]) if len(argv) > 3 else None)
        print(json.dumps(records))
    elif argv[0] == "edges":
        n = int(argv[2])
        width, records = build(argv[1], n)
        edges = sum(len(r["depends_on"]) for r in records)
        print(f"issues {n} width {width} records {len(records)} edges {edges}")
    elif argv[0] == "dependents":
        records = json.loads(Path(argv[1]).read_text())
        print(sum(argv[2] in r["depends_on"] for r in records))
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
