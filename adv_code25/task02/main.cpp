#include <bits/stdc++.h>
#define ll long long
using namespace std;

ll powll(ll b, ll a) {
    ll res = 1;
    while(a--) {
        res *= b;
    }

    return res;
}

ll number_len(ll x) {
    return log10(x) + 1;
}

/* x = abcabc -> */
/*     x / (10 ** (len(x)/2)) = x % (10 ** (len(x)/2)) */
ll part1(vector<pair<ll, ll>> input) {
    ll res = 0;
    for (auto [n1, n2] : input) {
        for (ll x = n1; x <= n2; x++) {
            ll len_x = number_len(x) / 2;
            ll exp = powll(10, len_x);
            if (x / exp == x % exp) {
                /* cout << x << endl; */
                res += x;
            }
        }
        /* cout << endl; */
    }

    return res;
}

ll part2(vector<pair<ll, ll>> input) {
    ll res = 0;
    for (auto [n1, n2] : input) {
        for (ll x = n1; x <= n2; x++) {
            int n = to_string(x).length();
        }
        cout << endl;
    }

    return res;
}

int main() {
    char x;
    ll num1, num2;
    vector<pair<ll, ll>> input;
    while (cin >> num1 >> x >> num2) {
        input.push_back(make_pair(num1, num2));
        cin >> x;
    }

    /* cout << part1(input) << endl; */
    cout << part2(input) << endl;
}
