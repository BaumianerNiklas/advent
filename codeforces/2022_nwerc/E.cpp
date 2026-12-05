#include <iostream>
#include <vector>
using namespace std;

using ll = long long;

int main() {
    ll a,b; char dumm;
    cin >> a; cin >> dumm; cin >> b;

    if (a < b - 1) {
        cout << "impossible\n";
        return 0;
    }
    
    int k = 1;
    ll ka = k*a; ll kb = k*b;
    while (ka > kb * (kb-1) / 2) {
        ++k;
        ka = k*a; kb = k*b;
    }

    b = kb; a = ka;
    vector<int> levels(b, 1);
    ll minl = b-1;
    ll sum = (b-1) * b / 2;

    while (sum != a) {
        levels[minl]--;
        levels[minl-1]++;
        sum--;
        
        if (levels[minl] == 0) minl--;
    }
    
    // for (int l = 0; l <= minl; ++l) {
    //     cout << "level " << l << ": " << levels[l] << endl;
    // }
    // cout << endl;

    cout << b << " " << b - 1 << "\n";
    int l = 1;
    int v = 1;
    for (int i = 2; i <= b; ++i) {
        cout << v << " " << i << "\n";
        if (--levels[v] == 0) v = i;
    }
    

}
