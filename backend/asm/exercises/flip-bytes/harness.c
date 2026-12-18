#include <stdio.h>

unsigned long flip(unsigned long x);

int main(void) {
	{
		long got = (long)flip(0x0102030405060708UL);
		printf("flip(%#lx) = %ld", 0x0102030405060708UL, got);
		if (got != (long)(0x0807060504030201L)) {
			printf(", expected %ld\n", (long)(0x0807060504030201L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)flip(0xffUL);
		printf("flip(%#lx) = %ld", 0xffUL, got);
		if (got != (long)((long)0xff00000000000000UL)) {
			printf(", expected %ld\n", (long)((long)0xff00000000000000UL));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)flip(0UL);
		printf("flip(%#lx) = %ld", 0UL, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	return 0;
}
