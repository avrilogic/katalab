#include <stdio.h>

long times8(long x);

int main(void) {
	{
		long got = (long)times8(1L);
		printf("times8(%ld) = %ld", 1L, got);
		if (got != (long)(8L)) {
			printf(", expected %ld\n", (long)(8L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)times8(-3L);
		printf("times8(%ld) = %ld", -3L, got);
		if (got != (long)(-24L)) {
			printf(", expected %ld\n", (long)(-24L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)times8(0L);
		printf("times8(%ld) = %ld", 0L, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)times8(1000000000L);
		printf("times8(%ld) = %ld", 1000000000L, got);
		if (got != (long)(8000000000L)) {
			printf(", expected %ld\n", (long)(8000000000L));
			return 1;
		}
		puts("");
	}
	return 0;
}
