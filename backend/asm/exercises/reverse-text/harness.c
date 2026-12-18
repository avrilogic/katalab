#include <stdio.h>
#include <string.h>

void reverse(char *text);

int main(void) {
	const char *cases[][2] = {{"abc", "cba"}, {"KataLab", "baLataK"}, {"x", "x"}, {"", ""}, {"abcd", "dcba"}};
	for (int i = 0; i < 5; i++) {
		char buf[32] = "";
		strcpy(buf + 1, cases[i][0]);
		reverse(buf + 1);
		printf("reverse(\"%s\") gives \"%s\"", cases[i][0], buf + 1);
		if (strcmp(buf + 1, cases[i][1]) != 0 || buf[0] != 0) {
			printf(", expected \"%s\"\n", cases[i][1]);
			return 1;
		}
		puts("");
	}
	return 0;
}
