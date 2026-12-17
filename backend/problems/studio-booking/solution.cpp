#include <string>
#include <vector>

#include <algorithm>

std::vector<std::vector<long long>> add_booking(std::vector<std::vector<long long>> blocks, std::vector<long long> booking) {
	long long start = booking[0], end = booking[1];
	std::vector<std::vector<long long>> out;
	std::size_t i = 0;
	for (; i < blocks.size() && blocks[i][1] < start; i++) {
		out.push_back(blocks[i]);
	}
	for (; i < blocks.size() && blocks[i][0] <= end; i++) {
		start = std::min(start, blocks[i][0]);
		end = std::max(end, blocks[i][1]);
	}
	out.push_back({start, end});
	for (; i < blocks.size(); i++) {
		out.push_back(blocks[i]);
	}
	return out;
}
