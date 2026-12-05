
#include <iomanip>
#include <iostream>
#include <cmath>
using namespace std;

using ll = long long;
using ld = long double;

ll count(ld r) {
    ll n = r;
    ll C = 0;
    for (int i = 1; i <= n;++i) {
        C += sqrt(r*r-i*i);
    }
    return 4 * C;
}

int main() {
    ll s;cin>>s;

    s+=1;
    if (s <= 4) {
        cout << setprecision(7) << sqrt(2) << "\n";
        return 0;
    }

    ld lo = 0;
    ld hi = sqrtl(s);
    while (hi-lo > 1e-6) {
        ld r = lo + (hi-lo)/2;
        ll c = count(r);
        if (c < s) {
            lo = r;
        } else {
            hi = r;
        }
    }

    cout << fixed << setprecision(7) << lo+(hi-lo)/2 << "\n";
}
