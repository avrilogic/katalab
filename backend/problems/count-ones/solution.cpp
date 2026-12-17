#include <string>
#include <vector>

long long count_ones(long long n) {
	long long count = 0;
	while (n != 0) {
		n &= n - 1;
		count++;
	}
	return count;
}
