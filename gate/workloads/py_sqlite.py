import sqlite3
from common import loop
c = sqlite3.connect(":memory:"); c.execute("create table t(a integer primary key, b text)")
def step(i):
    c.executemany("insert into t(b) values(?)", [(f"row {i} {j}",) for j in range(50)])
    return repr(c.execute("select count(*), max(b), sum(length(b)) from t where b like '%7%'").fetchone()).encode()
loop(step, 0.002)
