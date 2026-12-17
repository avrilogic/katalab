#include <string>
#include <vector>

long long stair_ways(long long steps) {
	long long here = 1, ahead = 1;
	for (long long i = 0; i < steps; i++) {
		long long next = here + ahead;
		here = ahead;
		ahead = next;
	}
	return here;
}
