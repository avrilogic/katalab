#include <stdio.h>
#include <stdlib.h>

long below(unsigned long a, unsigned long b);

int main(void) {
	{
		long got = (long)below(1UL, 2UL);
		printf("below(%lu, %lu) = %ld", 1UL, 2UL, got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)below(2UL, 1UL);
		printf("below(%lu, %lu) = %ld", 2UL, 1UL, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)below(3UL, 3UL);
		printf("below(%lu, %lu) = %ld", 3UL, 3UL, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)below(1UL, 18446744073709551615UL);
		printf("below(%lu, %lu) = %ld", 1UL, 18446744073709551615UL, got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)below(18446744073709551615UL, 1UL);
		printf("below(%lu, %lu) = %ld", 18446744073709551615UL, 1UL, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	return 0;
}
