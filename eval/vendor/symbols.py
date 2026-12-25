"""symbols.py LIB STEPS    name the function around every file offset of LIB in the output of step.c, and show the code there"""
import bisect, re, subprocess, sys
lib, steps = sys.argv[1:]; seg = [(int(a, 16), int(b, 16), int(c, 16)) for a, b, c in re.findall(r"LOAD\s+(0x\w+) (0x\w+) 0x\w+ (0x\w+)", subprocess.run(["readelf", "-lW", lib], capture_output=True, text=True).stdout)]
sym = []
for f in ([], ["-D"]):
    for l in subprocess.run(["nm", "-n", "--defined-only", "-C"] + f + [lib], capture_output=True, text=True).stdout.splitlines():
        a, t, n = l.split(" ", 2)
        if t in "tTwWiu": sym.append((int(a, 16), n))
sym = sorted(set(sym)); A = [x[0] for x in sym]; seen = set(); print("symbols", len(sym))
for l in open(steps):
    if l.startswith("=="): print(l.strip()); seen = set()
    m = re.match(r"(\S+) x(\d+) (\S+) file\+(0x\w+)", l)
    if not m or not m[3].endswith(lib.split("/")[-1]): 
        if m: print(l.strip())
        continue
    o = int(m[4], 16); v = next((o - s[0] + s[1] for s in seg if s[0] <= o < s[0] + s[2]), None); i = bisect.bisect_right(A, v) - 1; n = sym[i] if i >= 0 else (0, "?"); print(f"{m[1]} x{m[2]} {n[1]}+{v - n[0]:#x} (address {v:#x})")
    if n[1] not in seen: seen.add(n[1]); print(subprocess.run(["objdump", "-d", "--no-show-raw-insn", f"--start-address={v:#x}", f"--stop-address={v + 90:#x}", lib], capture_output=True, text=True).stdout.split(">:\n")[-1])
