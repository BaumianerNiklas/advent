#include <iostream>
#include <numeric>
using namespace std;

int main() {
    int c,d; cin>>c>>d;

    int a=-1;int b=-1;
    for (int i = c; i <= d; ++i) {
        string s;
        cin >> s;

        if (s.starts_with("Fizz"sv)) {
            if (a == -1) a = i;
            else a = gcd(a, i);
        }
        if (s.ends_with("Buzz"sv)) {
            if (b == -1) b = i;
            else b = gcd(b, i);
        }
    }

    if (a == -1) a = d + 1;
    if (b == -1) b = d + 1;

    cout << a << " " << b << "\n";
}