#include <algorithm>
#include <ios>
#include <iostream>
#include <unordered_map>
#include <unordered_set>
#include <utility>
#include <vector>
using namespace std;
using ll = long long;
using pll = pair<ll, ll>;
using vll = vector<ll>;
template <typename K, typename V>
using umap = unordered_map<K, V>;

void testcase() {
    int n; cin >> n;
    vector<int> a(n);
    umap<int, int> counts = {};
    counts.max_load_factor(0.7f);
    counts.reserve(n);
    vector<int> taken;
    taken.reserve(n);
    for (int i=0;i<n;++i) {
        cin >> a[i];
        ++counts[a[i]];
    }

    sort(a.begin(), a.end());
    int mex = 0;
    for (auto x : a) {
        if (x == mex) ++mex;
    }

    unordered_set<int> possible;
    for (auto x : a) {
        possible.insert(mex + x);
    }

    int q; cin >> q;
    int result = 0;
    umap<int, int> memo;

    while (q--) {
        int k; cin >> k;
        if (!possible.contains(k)) {
            result ^= mex;
            continue;
        }
        if (memo.contains(k)) {
            result ^= memo[k];
            continue;
        }

        int next = 0;

        while (1) {
            auto it = counts.find(next);
            if (it != counts.end() && it->second > 0) {
                --it->second;
                taken.push_back(next++);
                continue;
            }
            int other = k-next;
            if (other >= 0 && other != next) {
                it = counts.find(other);
                if (it != counts.end() && it->second > 0) {
                    --it->second;
                    taken.push_back(k-next++);
                    continue;
                }
            }
            memo[k] = next;
            result ^= next;
            for (auto x : taken) ++counts[x];
            taken.clear();
            break;
        }
    }

    cout << result << "\n";
}

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);
    ll T;
    cin>>T;

    while (T--) testcase();
}
