#include <stdio.h>
#include <string.h>

void upper(char *text);

int main(void) {
	const char *cases[][2] = {{"hello", "HELLO"}, {"KataLab 42!", "KATALAB 42!"}, {"", ""}, {"a-z{`", "A-Z{`"}};
	for (int i = 0; i < 4; i++) {
		char buf[32];
		strcpy(buf, cases[i][0]);
		upper(buf);
		printf("upper(\"%s\") gives \"%s\"", cases[i][0], buf);
		if (strcmp(buf, cases[i][1]) != 0) {
			printf(", expected \"%s\"\n", cases[i][1]);
			return 1;
		}
		puts("");
	}
	return 0;
}
