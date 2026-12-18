#include <stdio.h>

long halve(long x);

int main(void) {
	{
		long got = (long)halve(10L);
		printf("halve(%ld) = %ld", 10L, got);
		if (got != (long)(5L)) {
			printf(", expected %ld\n", (long)(5L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)halve(7L);
		printf("halve(%ld) = %ld", 7L, got);
		if (got != (long)(3L)) {
			printf(", expected %ld\n", (long)(3L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)halve(-8L);
		printf("halve(%ld) = %ld", -8L, got);
		if (got != (long)(-4L)) {
			printf(", expected %ld\n", (long)(-4L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)halve(-7L);
		printf("halve(%ld) = %ld", -7L, got);
		if (got != (long)(-4L)) {
			printf(", expected %ld\n", (long)(-4L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)halve(-1L);
		printf("halve(%ld) = %ld", -1L, got);
		if (got != (long)(-1L)) {
			printf(", expected %ld\n", (long)(-1L));
			return 1;
		}
		puts("");
	}
	return 0;
}
