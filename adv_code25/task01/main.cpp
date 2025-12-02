#include <bits/stdc++.h>
using namespace std;

#define MOD(x, m) (((x)+(m))%(m))

int part1(vector<pair<char, int>> input) {
    int val = 50;
    int res = 0;
    int M = 100;

    for (auto [d, n] : input) {
        n %= 100;
        /* cout << val << " " << d << "," << n << endl; */
        if (d == 'L') {
            val = MOD(val - n, M);
        } else {
            val = MOD(val + n, M);
        }

        if (val == 0) {
            res++;
        }
    }

    return res;
}

int part2(vector<pair<char, int>> input) {
    int val = 50;
    int new_val;
    int res = 0;
    int M = 100;

    for (auto [d, n] : input) {
        res += n / 100;
        n %= 100;
        /* cout << res << " " << val << " " << d << "," << n << endl; */
        if (d == 'L') {
            new_val = val - n;
            if (new_val <= 0 && val != 0) {
                res++;
            }
            new_val = MOD(new_val, M);
        } else {
            new_val = val + n;
            if (new_val >= 100) {
                res++;
            }
            new_val = MOD(new_val, M);
        }

        val = new_val;
    }

    return res;
}

int main() {
    char d;
    int num;
    vector<pair<char, int>> input;
    while (cin >> d >> num) {
        input.push_back(make_pair(d, num));
    }

    /* cout << part1(input) << endl; */
    cout << part2(input) << endl;
}
