#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <ctype.h>
#include <string.h>

bool is_mirror(const char *text) {
	size_t n = strlen(text);
	if (n == 0) {
		return true;
	}
	size_t i = 0, j = n - 1;
	while (i < j) {
		unsigned char a = (unsigned char)text[i], b = (unsigned char)text[j];
		if (!isalnum(a)) {
			i++;
		} else if (!isalnum(b)) {
			j--;
		} else if (tolower(a) != tolower(b)) {
			return false;
		} else {
			i++;
			j--;
		}
	}
	return true;
}
