#include <bits/stdc++.h>
using namespace std;

using ll = long long;
using pp = pair<ll, ll>;
const ll oo = 1987654321987654321;


vector<pp> neighbours8(vector<string> G, pp v) {
  vector<pp> res;
  auto [row, col] = v;

  for (ll i = -1; i <= 1; i++) {
    for (ll j = -1; j <= 1; j++) {
      if (i == 0 && j == 0)
        continue;
      if (row + i < 0
          || row + i >= G.size()
          || col + j < 0
          || col + j >= G[0].size()
        )
        continue;
      
      if (G[row + i][col + j] == '@') {
        res.push_back(make_pair(row + i, col + j));
      }
    }
  }
   
  return res;
}

ll part1(vector<string> lines) {
  string line;
  ll res = 0;

  for (ll row = 0; row < lines.size(); row++) {
    line = lines[row];
    for (ll col = 0; col < line.size(); col++) {
      if (line[col] == '@') {
        ll nb = neighbours8(lines, make_pair(row, col)).size();
        if (nb < 4) {
          res++;
        }
      }
    }
  }

  return res;
}

ll count_unremoved_neighbours(vector<pp> nbs, vector<vector<bool>> removed) {
  ll res = 0;
  for (auto [row, col] : nbs) {
    if (!removed[row][col])
      res++;
  }

  return res;
} 

ll part2(vector<string> lines) {
  ll res = 0;
  vector<vector<bool>> removed = vector<vector<bool>>(lines.size(), vector<bool>(lines[0].size(), false));
  queue<pp> Q;

  for (ll row = 0; row < lines.size(); row++) {
    for (ll col = 0; col < lines[0].size(); col++) {
      if (lines[row][col] == '@') {
        Q.push(make_pair(row, col));
      }
    }
  }

  while (!Q.empty()) {
    pp v = Q.front(); Q.pop();
    auto [row, col] = v;

    if (removed[row][col]) {
      continue;
    }

    vector<pp> nbs = neighbours8(lines, v);
    if (count_unremoved_neighbours(nbs, removed) < 4) {
      removed[row][col] = true;
      for (auto nb : nbs) {
        Q.push(nb);
      }
    }
  }

  for (auto line : removed) {
    for (auto i : line) {
      res += i ? 1 : 0;
    }
  }


  return res;
}

int main() {
  string line;
  vector<string> lines;
  vector<vector<pp>> G;

  while (cin >> line) {
    lines.push_back(line);
  }

  cout << part1(lines) << endl;
  cout << part2(lines) << endl;

}