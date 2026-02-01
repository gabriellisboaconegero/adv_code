#include <bits/stdc++.h>
using namespace std;
using ll = long long;
using edge = bool;
using rangeT = pair<ll, ll>;
using eventT = pair<ll, ll>;


ll part1(vector<rangeT> ranges, vector<ll> ids) {
  ll res = 0;

  for (auto id : ids) {
    for (auto [rm, rM] : ranges) {
      if (id >= rm && id <= rM) {
        // printf("%lld in (%lld, %lld)\n", id, rm, rM);
        res++;
        break;
      }
    }
  }

  return res;
}

bool intersection(rangeT r1, rangeT r2, rangeT *r3) {
  auto [r1a, r1b] = r1;
  auto [r2a, r2b] = r2;

  ll ma = min(r1a, r2a);
  ll mb = min(r1b, r2b);
  ll MA = max(r1a, r2a);
  ll MB = max(r1b, r2b);

  r3->first = MA;
  r3->first = mb;
  return MA <= mb;
}

ll part2_old(vector<rangeT> ranges, vector<ll> ids) {
  vector<vector<edge>> g(ranges.size(), vector<edge>(ranges.size()));

  for (ll u = 0; u < ranges.size(); u++) {
    for (ll v = 0; v < ranges.size(); v++) {
      rangeT r1 = ranges[u];
      rangeT r2 = ranges[v];
      rangeT r3;
      if (intersection(r1, r2, &r3)) {
        g[u][v] = true;
      }
    }
  }

  for (ll u = 0; u < g.size(); u++) {
    printf("%d", g[u][0] ? 1 : 0);
    for (ll v = 1; v < g.size(); v++) {
      printf(",%d", g[u][v] ? 1 : 0);
    }
    printf("\n");
  }

  return 0;
}

const ll OPEN_EVENT = 0;
const ll CLOSE_EVENT = 1;

ll part2(vector<rangeT> ranges, vector<ll> ids) {
  ll res = 0;
  vector<eventT> events;
  stack<eventT> st;

  for (auto [a, b] : ranges) {
    events.push_back(make_pair(a, OPEN_EVENT));
    events.push_back(make_pair(b, CLOSE_EVENT));
  }

  sort(events.begin(), events.end(), [](const eventT &e1, const eventT &e2){
        auto [v1, t1] = e1;
        auto [v2, t2] = e2;
        return v1 == v2 ? e1 < e2 : v1 < v2;
      });

  // for (auto [v, t] : events) {
  //   printf("%lld, %lld\n", v, t);
  // }
  
  st.push(events[0]);

  for (ll i = 1; i < events.size(); i++) {
    auto [v, t] = events[i];
    if (t == CLOSE_EVENT) {
      auto [vTop, tTop] = st.top();
      st.pop();
      if (st.empty()) {
        res += v - vTop + 1;
      }
    } else {
      st.push(events[i]);
    }
  }

  return res;
}

int main() {
  string line;
  vector<rangeT> ranges;
  vector<ll> ids;
  ll n1, n2;
  char x;

  do {
    getline(cin, line);
    if (line.size() > 0) {
      istringstream is(line);
      is >> n1 >> x >> n2;
      ranges.push_back(make_pair(n1, n2));
    }
  } while (line.size() > 0);

  while (cin >> n1) {
    ids.push_back(n1);
  }

  cout << part1(ranges, ids) << endl;
  cout << part2(ranges, ids) << endl;

}