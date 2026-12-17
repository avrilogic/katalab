#include <string>
#include <vector>

#include <cstdlib>
#include <limits>

long long cable_length(std::vector<std::vector<long long>> posts) {
	const std::size_t n = posts.size();
	std::vector<bool> inside(n);
	std::vector<long long> dist(n, std::numeric_limits<long long>::max());
	long long total = 0;
	if (n > 0) {
		dist[0] = 0;
	}
	for (std::size_t round = 0; round < n; round++) {
		std::size_t u = n;
		for (std::size_t i = 0; i < n; i++) {
			if (!inside[i] && (u == n || dist[i] < dist[u])) {
				u = i;
			}
		}
		inside[u] = true;
		total += dist[u];
		for (std::size_t v = 0; v < n; v++) {
			const long long d = std::llabs(posts[v][0] - posts[u][0]) + std::llabs(posts[v][1] - posts[u][1]);
			if (!inside[v] && d < dist[v]) {
				dist[v] = d;
			}
		}
	}
	return total;
}
