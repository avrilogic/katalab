#include <stdio.h>
#include <string.h>

long to_decimal(unsigned long x, char *out);

int main(void) {
	unsigned long cases[] = {0, 7, 42, 1000, 18446744073709551615UL};
	const char *want[] = {"0", "7", "42", "1000", "18446744073709551615"};
	for (int i = 0; i < 5; i++) {
		char out[32];
		memset(out, '#', sizeof out);
		long n = to_decimal(cases[i], out);
		out[31] = 0;
		printf("to_decimal(%lu) wrote \"%s\" and returned %ld", cases[i], out, n);
		if (strcmp(out, want[i]) != 0 || n != (long)strlen(want[i])) {
			printf(", expected \"%s\" and %zu\n", want[i], strlen(want[i]));
			return 1;
		}
		puts("");
	}
	return 0;
}
