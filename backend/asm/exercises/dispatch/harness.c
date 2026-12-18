#include <stdio.h>

long apply(long op, long a, long b);

int main(void) {
	{
		long got = (long)apply(0L, 6L, 3L);
		printf("apply(%ld, %ld, %ld) = %ld", 0L, 6L, 3L, got);
		if (got != (long)(9L)) {
			printf(", expected %ld\n", (long)(9L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)apply(1L, 6L, 3L);
		printf("apply(%ld, %ld, %ld) = %ld", 1L, 6L, 3L, got);
		if (got != (long)(3L)) {
			printf(", expected %ld\n", (long)(3L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)apply(2L, 6L, 3L);
		printf("apply(%ld, %ld, %ld) = %ld", 2L, 6L, 3L, got);
		if (got != (long)(18L)) {
			printf(", expected %ld\n", (long)(18L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)apply(3L, 6L, 3L);
		printf("apply(%ld, %ld, %ld) = %ld", 3L, 6L, 3L, got);
		if (got != (long)(2L)) {
			printf(", expected %ld\n", (long)(2L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)apply(4L, 6L, 3L);
		printf("apply(%ld, %ld, %ld) = %ld", 4L, 6L, 3L, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)apply(-1L, 6L, 3L);
		printf("apply(%ld, %ld, %ld) = %ld", -1L, 6L, 3L, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	return 0;
}
