vals = []
try:
    while True:
        vals.append(input())
except EOFError:
    pass

def part1_old(vals):
    r = 0
    for string in vals:
        v1 = 0
        i1 = 0
        for i, v in enumerate(string[:-1]):
            if int(v) > v1:
                v1 = int(v)
                i1 = i
        v2 = 0
        for v in string[i1+1:]:
            if int(v) > v2:
                v2 = int(v)
        r += 10*v1 + v2
    return r

def part(k, vals):
    r = 0

    # for val in [vals[3]]:
    for val in vals:
        S = [int(x) for x in val]
        dp = [([0]*len(S)).copy() for _ in range(k)]

        dp[0][0] = S[0]
        for i in range(1, len(S)):
            dp[0][i] = max(S[i], dp[0][i-1])
        
        for i in range(1, k):
            for j in range(i, len(S)):
                dp[i][j] = max(dp[i][j-1], 10*dp[i-1][j-1]+S[j])
    
        r += dp[-1][-1]
        # print(S)
        # for i in dp:
        #     print(i)
    
    return r

def part1(vals):
    return part(2, vals)

def part2(vals):
    return part(12, vals)

print(part1(vals))
print(part2(vals))