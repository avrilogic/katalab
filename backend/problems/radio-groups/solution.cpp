#include <string>
#include <vector>

#include <numeric>
#include <utility>

class Circles {
  public:
	explicit Circles(std::size_t n) : leader_(n), size_(n, 1) { std::iota(leader_.begin(), leader_.end(), std::size_t{0}); }

	std::size_t find(std::size_t x) {
		while (leader_[x] != x) {
			leader_[x] = leader_[leader_[x]];
			x = leader_[x];
		}
		return x;
	}

	// Joins the circles of a and b; false if they were one already.
	bool join(std::size_t a, std::size_t b) {
		a = find(a);
		b = find(b);
		if (a == b) {
			return false;
		}
		if (size_[a] < size_[b]) {
			std::swap(a, b);
		}
		leader_[b] = a;
		size_[a] += size_[b];
		return true;
	}

  private:
	std::vector<std::size_t> leader_, size_;
};

long long count_groups(long long n, std::vector<std::vector<long long>> links) {
	Circles circles(static_cast<std::size_t>(n));
	long long groups = n;
	for (const auto &l : links) {
		if (circles.join(static_cast<std::size_t>(l[0]), static_cast<std::size_t>(l[1]))) {
			groups--;
		}
	}
	return groups;
}
