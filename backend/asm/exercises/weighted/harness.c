#include <stdio.h>
#include <stdlib.h>

long weighted(long a, long b, long c, long d, long e, long f);

int main(void) {
	{
		long got = (long)weighted(1L, 0L, 0L, 0L, 0L, 0L);
		printf("weighted(%ld, %ld, %ld, %ld, %ld, %ld) = %ld", 1L, 0L, 0L, 0L, 0L, 0L, got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)weighted(0L, 0L, 0L, 0L, 0L, 1L);
		printf("weighted(%ld, %ld, %ld, %ld, %ld, %ld) = %ld", 0L, 0L, 0L, 0L, 0L, 1L, got);
		if (got != (long)(6L)) {
			printf(", expected %ld\n", (long)(6L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)weighted(1L, 1L, 1L, 1L, 1L, 1L);
		printf("weighted(%ld, %ld, %ld, %ld, %ld, %ld) = %ld", 1L, 1L, 1L, 1L, 1L, 1L, got);
		if (got != (long)(21L)) {
			printf(", expected %ld\n", (long)(21L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)weighted(6L, 5L, 4L, 3L, 2L, 1L);
		printf("weighted(%ld, %ld, %ld, %ld, %ld, %ld) = %ld", 6L, 5L, 4L, 3L, 2L, 1L, got);
		if (got != (long)(56L)) {
			printf(", expected %ld\n", (long)(56L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)weighted(-1L, 2L, -3L, 4L, -5L, 6L);
		printf("weighted(%ld, %ld, %ld, %ld, %ld, %ld) = %ld", -1L, 2L, -3L, 4L, -5L, 6L, got);
		if (got != (long)(21L)) {
			printf(", expected %ld\n", (long)(21L));
			return 1;
		}
		puts("");
	}
	return 0;
}
