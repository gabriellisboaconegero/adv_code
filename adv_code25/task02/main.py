import re

v = input().split(',')
r = 0
for x in v:
    x_ = x.split('-')
    a = int(x_[0])
    b = int(x_[1])
    rex = r"^([0-9]+)\1+$"
    for i in range(a, b+1):
        if re.match(rex, str(i)):
            r += i
print(r)