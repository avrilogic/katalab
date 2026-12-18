#include <stdio.h>

long ones(unsigned long x);

int main(void) {
	{
		long got = (long)ones(0UL);
		printf("ones(%lu) = %ld", 0UL, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)ones(1UL);
		printf("ones(%lu) = %ld", 1UL, got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)ones(0xffUL);
		printf("ones(%lu) = %ld", 0xffUL, got);
		if (got != (long)(8L)) {
			printf(", expected %ld\n", (long)(8L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)ones(0x8000000000000001UL);
		printf("ones(%lu) = %ld", 0x8000000000000001UL, got);
		if (got != (long)(2L)) {
			printf(", expected %ld\n", (long)(2L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)ones(18446744073709551615UL);
		printf("ones(%lu) = %ld", 18446744073709551615UL, got);
		if (got != (long)(64L)) {
			printf(", expected %ld\n", (long)(64L));
			return 1;
		}
		puts("");
	}
	return 0;
}
