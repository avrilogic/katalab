#include <string>
#include <vector>

long long count_keepings(std::string banner, std::string word) {
	const long long mod = 1000000007;
	std::vector<long long> ways(word.size() + 1, 0);
	ways[0] = 1;
	for (char ch : banner) {
		for (std::size_t j = word.size(); j > 0; j--) {
			if (word[j - 1] == ch) {
				ways[j] = (ways[j] + ways[j - 1]) % mod;
			}
		}
	}
	return ways[word.size()];
}
