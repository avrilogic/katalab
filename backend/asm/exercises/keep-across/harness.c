#include <stdio.h>

long sum_squares(long a, long b);
long square(long x);

// It spoils every register a callee may change, as any C function may.
long square(long x) {
	long r = x * x;
	__asm__ volatile("mov $0x5a5a5a5a, %%rcx\n\tmov $0x5a5a5a5a, %%rdx\n\tmov $0x5a5a5a5a, %%rsi\n\tmov $0x5a5a5a5a, %%rdi\n\t"
			 "mov $0x5a5a5a5a, %%r8\n\tmov $0x5a5a5a5a, %%r9\n\tmov $0x5a5a5a5a, %%r10\n\tmov $0x5a5a5a5a, %%r11"
			 ::: "rcx", "rdx", "rsi", "rdi", "r8", "r9", "r10", "r11");
	return r;
}

int main(void) {
	long cases[][3] = {{3, 4, 25}, {0, 7, 49}, {-2, -3, 13}, {1000, 1, 1000001}};
	for (int i = 0; i < 4; i++) {
		long got = sum_squares(cases[i][0], cases[i][1]);
		printf("sum_squares(%ld, %ld) = %ld", cases[i][0], cases[i][1], got);
		if (got != cases[i][2]) {
			printf(", expected %ld\n", cases[i][2]);
			return 1;
		}
		puts("");
	}
	return 0;
}
