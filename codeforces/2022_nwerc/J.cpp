#include <algorithm>
#include <queue>
#include <iostream>
#include <vector>
using namespace std;

using ll = long long;
using ld = long double;
using pii = pair<int, int>;

struct sus {
    int l,r,i;
};

bool operator<(const sus& a, const sus& b) {
    return (a.l < b.l) || (a.l == b.l && a.r > b.r); 
}

bool cmpend(const sus& a, const sus&b) {
    return a.r < b.r;
}

int main() {
    int n; cin >> n;
    vector<sus> times(n);
    for (int i = 0; i < n;++i) {
        int a,s;cin>>a>>s;
        times[i] = {a, a+s, i};
    }

    vector<vector<int>> adjlist(n);
    vector<int> deg(n, 0);
    sort(times.begin(), times.end());

    outer: 
    for (int i = 0; i < n; ++i) {
        auto end = upper_bound(times.begin() + i, times.end(), times[i], cmpend);
        for (auto it = times.begin() + i + 1; it != end; it += 1) {
            adjlist[i].push_back(it->i);
            deg[it->i]++;
        }
    }

    for ( auto &d : deg) cout << d << " ";
    cout << endl;
    
    for (int i =0;i<n;++i) {
        cout << i << ": ";
        for (auto &x : adjlist[i]) cout << x << ", ";
        cout << endl;
    }

    vector<int> c(n, 0);
    queue<int> q;

    for (int i = 0; i < n; ++i) {
        if (deg[i] == 0) q.push(i);
    }

    while (!q.empty()) {
        int v = q.front();
        q.pop();
        for (auto &u : adjlist[v]) {
            c[u] = max(c[u], c[v] + 1);
            q.push(u);
        }
    }
    
    for (int i = 0; i < n; ++i) cout << c[i] << " \n"[i == n-1];
}
