#include <iomanip>
#include <ios>
#include <iostream>
#include <cmath>
using namespace std;

using ll = long long;
using ld = long double;

int h,r,da,dw;

ld center(ld hw) {
    ld cw = hw/2;
    ld ha = h-hw;
    ld ca = ha/2;
   
    return (da*ca*ha+dw*cw*hw)/((ld)(da*ha+dw*hw));
}

int main() {
    cin>>h>>r>>da>>dw;

    ld lo = 0;
    ld hi = h;
    while (hi-lo > 1e-7) {
        ld m1 = lo + (hi-lo)/3;
        ld m2 = hi - (hi-lo)/3;
        ld f1 = center(m1);
        ld f2 = center(m2);
        if (f1 <= f2) hi = m2;
        if (f1 >= f2) lo = m1;
    } 

    cout << fixed << setprecision(9) << lo + (hi-lo)/2 << "\n";
}
