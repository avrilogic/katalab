#include <stdio.h>
#include <stdlib.h>

long larger(long a, long b);

int main(void) {
	{
		long got = (long)larger(3L, 8L);
		printf("larger(%ld, %ld) = %ld", 3L, 8L, got);
		if (got != (long)(8L)) {
			printf(", expected %ld\n", (long)(8L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)larger(8L, 3L);
		printf("larger(%ld, %ld) = %ld", 8L, 3L, got);
		if (got != (long)(8L)) {
			printf(", expected %ld\n", (long)(8L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)larger(-1L, -9L);
		printf("larger(%ld, %ld) = %ld", -1L, -9L, got);
		if (got != (long)(-1L)) {
			printf(", expected %ld\n", (long)(-1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)larger(-9L, -1L);
		printf("larger(%ld, %ld) = %ld", -9L, -1L, got);
		if (got != (long)(-1L)) {
			printf(", expected %ld\n", (long)(-1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)larger(5L, 5L);
		printf("larger(%ld, %ld) = %ld", 5L, 5L, got);
		if (got != (long)(5L)) {
			printf(", expected %ld\n", (long)(5L));
			return 1;
		}
		puts("");
	}
	return 0;
}
