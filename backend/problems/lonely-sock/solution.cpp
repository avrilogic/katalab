#include <string>
#include <vector>

long long lonely_sock(std::vector<long long> socks) {
	long long x = 0;
	for (long long s : socks) {
		x ^= s;
	}
	return x;
}
