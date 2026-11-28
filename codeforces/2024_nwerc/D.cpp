#include <algorithm>
#include <iostream>
#include <vector>
using namespace std;

using ll = long long;

ll total = 0;
int n;
vector<int> p;
vector<int> rest;

void count(int i, ll t, ll goal) {
    if (i == n) return;
    if (t >= goal) {
        total += 1;
        return;
    }
    if (t + rest[i] < goal) return;

    for (int j = i + 1; j < n; ++j) {
        count(j, t+p[j], goal);
    }
}

int main() {
    cin >> n;
    p.resize(n);
    rest.resize(n);
    ll goal = 0;
    for (auto &x : p) {
        cin >> x;
        goal += x;
    }

    sort(p.begin(), p.end(), greater{});

    rest[n-1] = p[n-1];
    for (int i = n - 2; i >= 0; --i) {
        rest[i] = p[i] + rest[i + 1];
    }

    goal = (goal / 2) + 1;

    for (int i = 0; i < n; ++i) {
        count(i, p[i], goal);
    }

    cout << total << "\n";
}
