#include <stdio.h>
#include <stdlib.h>

long opposite(long a, long b);

int main(void) {
	{
		long got = (long)opposite(2L, 9L);
		printf("opposite(%ld, %ld) = %ld", 2L, 9L, got);
		if (got != (long)(7L)) {
			printf(", expected %ld\n", (long)(7L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)opposite(9L, 2L);
		printf("opposite(%ld, %ld) = %ld", 9L, 2L, got);
		if (got != (long)(-7L)) {
			printf(", expected %ld\n", (long)(-7L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)opposite(-4L, -4L);
		printf("opposite(%ld, %ld) = %ld", -4L, -4L, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)opposite(-3L, 5L);
		printf("opposite(%ld, %ld) = %ld", -3L, 5L, got);
		if (got != (long)(8L)) {
			printf(", expected %ld\n", (long)(8L));
			return 1;
		}
		puts("");
	}
	return 0;
}
