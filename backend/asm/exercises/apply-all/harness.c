#include <stdio.h>

long apply_all(long *numbers, long count, long (*f)(long));

// They spoil every register a callee may change, as any C function may.
#define SPOIL                                                                                                                   \
	__asm__ volatile("mov $0x5a5a5a5a, %%rcx\n\tmov $0x5a5a5a5a, %%rdx\n\tmov $0x5a5a5a5a, %%rsi\n\tmov $0x5a5a5a5a, %%rdi\n\t" \
			 "mov $0x5a5a5a5a, %%r8\n\tmov $0x5a5a5a5a, %%r9\n\tmov $0x5a5a5a5a, %%r10\n\tmov $0x5a5a5a5a, %%r11"          \
			 ::: "rcx", "rdx", "rsi", "rdi", "r8", "r9", "r10", "r11")
static long twice(long x) {
	SPOIL;
	return 2 * x;
}
static long negate(long x) {
	SPOIL;
	return -x;
}

int main(void) {
	long a[] = {1, 2, 3, 4};
	long got = apply_all(a, 4, twice);
	printf("apply_all({1, 2, 3, 4}, twice) gives {%ld, %ld, %ld, %ld} and %ld", a[0], a[1], a[2], a[3], got);
	if (a[0] != 2 || a[1] != 4 || a[2] != 6 || a[3] != 8 || got != 20) {
		printf(", expected {2, 4, 6, 8} and 20\n");
		return 1;
	}
	puts("");
	long b[] = {5, -7};
	got = apply_all(b, 2, negate);
	printf("apply_all({5, -7}, negate) gives {%ld, %ld} and %ld", b[0], b[1], got);
	if (b[0] != -5 || b[1] != 7 || got != 2) {
		printf(", expected {-5, 7} and 2\n");
		return 1;
	}
	puts("");
	got = apply_all(b, 0, twice);
	printf("apply_all({}, twice) = %ld", got);
	if (got != 0) {
		printf(", expected 0\n");
		return 1;
	}
	puts("");
	return 0;
}
