#include <algorithm>
#include <bits/stdc++.h>
using namespace std;

vector<int> ps;
int goal;
int n;
int mem[60*10000][60];
int h(int seats, int i) {
    if (seats >= goal) return 1;
    if (i >= n) return 0;

    if (mem[seats][i] != -1) {
        return mem[seats][i] ;
    }

    int res = h(seats + ps[i], i + 1) + h(seats, i+1);
    mem[seats][i] = res;
    return res;
}

int main() {
    cin>>n;
    ps.resize(n);

    for (auto &row : mem) {
        fill(begin(row), end(row), -1);
    }
    int total = 0;
    for (auto &x:ps) cin >> x, total += x;
    goal = total/2+1;
    sort(ps.begin(), ps.end(),greater{});

    cout << h(0, 0) << "\n";
}
