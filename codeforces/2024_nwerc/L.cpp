#include <bits/stdc++.h>
using namespace std;
int n,m,x,y;
vector<int> s,b;

bool attempt(int a) {
    int shelf = 0;
    int h = s[shelf];
    for (int i = 0; i < m; ++i) {
        int j = i / x;
        if (j >= n - a) {
            shelf = n-a + (i-x*(n-a))/y;
        } else shelf = j;
        if (shelf >= n) return false;
        h = s[shelf];
        if (b[i] > h) return false;
    }
    return true;
}

int main() {
    cin>>n>>m>>x>>y;
    s.resize(n);b.resize(m);
    for (auto &x:s)cin>>x;
    for (auto &x:b)cin>>x;

    sort(s.begin(),s.end(),greater{});
    sort(b.begin(),b.end(),greater{});

    if (!attempt(0)) {
        cout << "impossible\n";
        return 0;
    }

    int lo = 0, hi = n, last = 0;
    while (lo<=hi) {
        int m = (lo+hi)/2;
        if (attempt(m)) lo=m+1, last = max(last, m);
        else hi = m-1;
    }

    cout << last << "\n";
}
