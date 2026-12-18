#include <stdio.h>

void reverse3(long *numbers);

int main(void) {
	long cases[][3] = {{1, 2, 3}, {7, 7, 9}, {-1, 0, 1}};
	long want[][3] = {{3, 2, 1}, {9, 7, 7}, {1, 0, -1}};
	for (int i = 0; i < 3; i++) {
		long n[5] = {111, cases[i][0], cases[i][1], cases[i][2], 222};
		reverse3(n + 1);
		printf("reverse3({%ld, %ld, %ld}) gives {%ld, %ld, %ld}", cases[i][0], cases[i][1], cases[i][2], n[1], n[2], n[3]);
		if (n[1] != want[i][0] || n[2] != want[i][1] || n[3] != want[i][2]) {
			printf(", expected {%ld, %ld, %ld}\n", want[i][0], want[i][1], want[i][2]);
			return 1;
		}
		if (n[0] != 111 || n[4] != 222) {
			printf(", but it wrote outside the three numbers\n");
			return 1;
		}
		puts("");
	}
	return 0;
}
