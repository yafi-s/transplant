import json, re
from common import loop
D = {f"k{i}": [i, str(i) * 3, {"x": i / 7}] for i in range(400)}
loop(lambda i: re.sub(r"k(\d)", r"q\1", json.dumps({**D, "i": i}, sort_keys=True)).encode(), 0.002)
