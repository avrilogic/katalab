#include <stdio.h>
#include <string.h>

void copy(char *to, const char *from, long n);

int main(void) {
	const char *from = "assembly copies bytes";
	long sizes[] = {0, 1, 8, 21};
	for (int i = 0; i < 4; i++) {
		char to[32];
		memset(to, '.', sizeof to);
		copy(to + 1, from, sizes[i]);
		printf("copy of %ld bytes", sizes[i]);
		if (memcmp(to + 1, from, (size_t)sizes[i]) != 0) {
			printf(": the bytes differ\n");
			return 1;
		}
		if (to[0] != '.' || to[1 + sizes[i]] != '.') {
			printf(": it wrote outside the %ld bytes\n", sizes[i]);
			return 1;
		}
		puts(": right");
	}
	return 0;
}
