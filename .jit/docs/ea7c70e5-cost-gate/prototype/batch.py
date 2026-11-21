"""batch.py <n> <width>: layered DAG; every issue past layer 0 depends on two issues of the previous layer."""
import json, sys
n, w = int(sys.argv[1]), int(sys.argv[2])
items = []
for i in range(n):
    layer, pos = divmod(i, w)
    deps = [] if layer == 0 else sorted({f"k{(layer-1)*w + pos}", f"k{(layer-1)*w + (pos+1) % w}"})
    deps = [d for d in deps if int(d[1:]) < n]
    items.append({"key": f"k{i}", "title": f"Fixture issue {i}", "type": "task", "depends_on": deps})
print(json.dumps(items))
