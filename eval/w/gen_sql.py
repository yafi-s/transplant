import sys
o = sys.stdout; o.write("create table t(a integer primary key, b text, c real); create index ix on t(b);\n"); i = 0
while True:
    o.write("begin;" + "".join(f"insert into t(b,c) values('row {i} {j * 7919 % 1009}', {i % 100}.25*{j});" for j in range(60)) + f"delete from t where a<={60 * (i - 30)};commit;\nselect {i},count(*),max(b),round(sum(c),3),group_concat(substr(b,1,9),'') from (select * from t where b like '%7%' order by b desc limit 40);\n"); o.flush(); i += 1
