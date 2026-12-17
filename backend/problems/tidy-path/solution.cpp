#include <string>
#include <vector>

#include <sstream>

std::string tidy_path(std::string path) {
	std::vector<std::string> folders;
	std::istringstream in(path);
	for (std::string part; std::getline(in, part, '/');) {
		if (part.empty() || part == ".") {
			continue;
		}
		if (part == "..") {
			if (!folders.empty()) {
				folders.pop_back();
			}
		} else {
			folders.push_back(part);
		}
	}
	std::string out;
	for (const auto &f : folders) {
		out += "/" + f;
	}
	return out.empty() ? "/" : out;
}
