"""The programs under test. Everything lives under /opt/t so that both machines run the same bytes."""
B, W, PY = "/opt/t/bin", "/opt/t/w", "/opt/t/python/bin/python3.12"
ENV = dict(LC_ALL="C", PYTHONPATH=W, PYTHONHASHSEED="0", PYTHONDONTWRITEBYTECODE="1", LD_LIBRARY_PATH="/opt/t/lib", OMP_NUM_THREADS="2", OPENBLAS_NUM_THREADS="2", HOME="/opt/t", PATH=B, UV_USE_IO_URING="0")
def py(name): return [PY, f"{W}/{name}.py"]
def pipe(s): return [f"{B}/bash", "-c", s.format(B=B, W=W, PY=PY)]
def P(name, cmd, what, warm=4, env=None, fresh=None, constructed=False, streams=None, moments=()): return dict(streams=streams, moments=list(moments), name=name, cmd=cmd, what=what, warm=warm, env=env or {}, fresh=cmd if fresh is None else fresh, constructed=constructed)
ALL = [
    P("bash_loop", [f"{B}/bash", f"{W}/bash_loop.sh"], "bash string handling"),
    P("perl_text", [f"{B}/perl", f"{W}/perl_text.pl"], "perl regular expressions"),
    P("py_idle", py("py_idle"), "Python, mostly asleep"),
    P("py_json", py("py_json"), "Python json and re"),
    P("py_sqlite", py("py_sqlite"), "Python with SQLite"),
    P("np_blas", py("np_blas"), "NumPy matrix products, OpenBLAS, 2 threads"),
    P("np_blas_mt", py("np_blas_mt"), "NumPy linear solve and products, OpenBLAS, 4 threads", env=dict(OPENBLAS_NUM_THREADS="4")),
    P("np_sort", py("np_sort"), "NumPy sorting (AVX-512 sort kernels)"),
    P("np_ufunc", py("np_ufunc"), "NumPy exp, tanh, sin, masks, reductions"),
    P("torch_mlp", py("torch_mlp"), "PyTorch small network, 2 threads", 8),
    P("torch_tf", py("torch_tf"), "PyTorch transformer training, 4 threads", 10, dict(OMP_NUM_THREADS="4")),
    P("torch_conv", py("torch_conv"), "PyTorch convolutions, code generated at run time by oneDNN", 8),
    P("node_json", ["/opt/t/lib/ld-linux-x86-64.so.2", "--library-path", "/opt/t/lib", f"{B}/node", f"{W}/node_json.js"], "Node.js JSON, UTF-8, base64, hashing"),
    P("java", ["/opt/t/jre/bin/java", "-XX:-UsePerfData", "-XX:+UseSerialGC", "-Xmx256m", "-cp", W, "Loop"], "Java, vector loops compiled at run time by HotSpot", 8),
    P("redis", py("redis_client"), "redis-server and a client, two processes"),
    P("sqlite_cli", pipe("{PY} {W}/gen_sql.py | {B}/sqlite3 -batch :memory:"), "sqlite3 shell fed through a pipe"),
    P("gzip", pipe("{PY} {W}/gen_text.py | {B}/gzip -c | {PY} {W}/chunkhash.py 50000"), "gzip in a pipeline"),
    P("zstd", pipe("{PY} {W}/gen_text.py | {B}/zstd -q -3 -T2 -c | {PY} {W}/chunkhash.py 200000"), "zstd, 2 workers, in a pipeline"),
    P("xz", pipe("{PY} {W}/gen_text.py | {B}/xz -1 -T2 --block-size=1MiB -c | {PY} {W}/chunkhash.py 20000"), "xz, 2 workers, in a pipeline"),
    P("openssl", [f"{B}/ossl", f"{W}/key.pem"], "OpenSSL AES-GCM, ChaCha20-Poly1305, SHA-2, SHA-3, RSA"),
    P("x264", pipe("{PY} {W}/gen_y4m.py | {B}/x264 --quiet --no-progress --demuxer y4m --threads 2 --preset fast --crf 24 -o - - | {PY} {W}/chunkhash.py 4000"), "x264, hand-written AVX-512", 5),
    P("x265", pipe("{PY} {W}/gen_y4m.py | {B}/x265 --log-level error --no-progress --asm avx512 --y4m --input - --pools 2 -F 2 --preset fast --crf 28 -o - | {PY} {W}/chunkhash.py 2000"), "x265 with its AVX-512 code switched on", 6,
      fresh=pipe("{PY} {W}/gen_y4m.py | {B}/x265 --log-level error --no-progress --y4m --input - --pools 2 -F 2 --preset fast --crf 28 -o - | {PY} {W}/chunkhash.py 2000")),
    P("ffmpeg_av1", [f"{B}/ffmpeg", "-nostdin", "-v", "error", "-stream_loop", "-1", "-c:v", "libdav1d", "-threads", "2", "-i", f"{W}/clip.ivf", "-f", "framemd5", "-flush_packets", "1", "pipe:1"], "ffmpeg decoding AV1 with dav1d, hand-written AVX-512", 5),
    P("llama", [f"{B}/llm", f"{W}/model.gguf", "/opt/t/llama"], "llama.cpp, SmolLM2-135M, greedy, 2 threads", 6, dict(LD_LIBRARY_PATH="/opt/t/lib:/opt/t/llama")),
    P("llama_avx512", [f"{B}/llm", f"{W}/model.gguf", "/opt/t/llama512"], "the same without llama.cpp's AMX library, so that it uses AVX-512 on every machine", 6, dict(LD_LIBRARY_PATH="/opt/t/lib:/opt/t/llama")),
    P("go_hash", [f"{B}/gohash"], "static Go program without libc"),
    P("regs", [f"{B}/regs"], "constructed: every AVX-512 register live across a loop", 2, constructed=True, fresh=[]),
    P("regs_vex", [f"{B}/regs", "x"], "constructed: also clears upper halves without changing lower halves", 2, constructed=True, fresh=[]),
    # moments: the first snapshot is taken inside the handler, the second outside it, the third at any moment
    P("in_handler", [f"{B}/in_handler"], "constructed: a timer signal's handler runs most of the time, on top of a loop with every AVX-512 register live", 2, constructed=True, fresh=[], streams=(b"m", b"h"), moments=("inside", "outside")),
    P("throw", [f"{B}/throw"], "constructed: C++ exceptions thrown through AVX-512 functions, 2 threads", 2, constructed=True),
]
# Tools for finding causes. Never in the results; run only when a request names them.
DIAGNOSTIC = [P("torch_ops", py("torch_ops"), "one hash per PyTorch operation", 8, dict(OMP_NUM_THREADS="4"))]
BY = {p["name"]: p for p in ALL + DIAGNOSTIC}
