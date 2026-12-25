import sqlite3
from common import loop
c = sqlite3.connect(":memory:"); c.execute("create table t(a integer primary key, b text)")
def step(i):  # the table keeps its size, so that every step costs the same
    c.executemany("insert into t(b) values(?)", [(f"row {i} {j}",) for j in range(50)]); c.execute("delete from t where a <= ?", (50 * (i - 40),))
    return repr(c.execute("select count(*), max(b), sum(length(b)) from t where b like '%7%'").fetchone()).encode()
loop(step)
