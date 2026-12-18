#include <stdio.h>
#include <stdlib.h>

long sum_to(long n);

int main(void) {
	{
		long got = (long)sum_to(1L);
		printf("sum_to(%ld) = %ld", 1L, got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)sum_to(4L);
		printf("sum_to(%ld) = %ld", 4L, got);
		if (got != (long)(10L)) {
			printf(", expected %ld\n", (long)(10L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)sum_to(0L);
		printf("sum_to(%ld) = %ld", 0L, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)sum_to(-3L);
		printf("sum_to(%ld) = %ld", -3L, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)sum_to(100000L);
		printf("sum_to(%ld) = %ld", 100000L, got);
		if (got != (long)(5000050000L)) {
			printf(", expected %ld\n", (long)(5000050000L));
			return 1;
		}
		puts("");
	}
	return 0;
}
