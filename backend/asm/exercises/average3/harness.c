#include <stdio.h>
#include <stdlib.h>

long average3(long a, long b, long c);

int main(void) {
	{
		long got = (long)average3(3L, 4L, 5L);
		printf("average3(%ld, %ld, %ld) = %ld", 3L, 4L, 5L, got);
		if (got != (long)(4L)) {
			printf(", expected %ld\n", (long)(4L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)average3(1L, 1L, 2L);
		printf("average3(%ld, %ld, %ld) = %ld", 1L, 1L, 2L, got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)average3(-3L, -3L, -4L);
		printf("average3(%ld, %ld, %ld) = %ld", -3L, -3L, -4L, got);
		if (got != (long)(-3L)) {
			printf(", expected %ld\n", (long)(-3L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)average3(-10L, 0L, 0L);
		printf("average3(%ld, %ld, %ld) = %ld", -10L, 0L, 0L, got);
		if (got != (long)(-3L)) {
			printf(", expected %ld\n", (long)(-3L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)average3(1000000000L, 2000000000L, 3000000000L);
		printf("average3(%ld, %ld, %ld) = %ld", 1000000000L, 2000000000L, 3000000000L, got);
		if (got != (long)(2000000000L)) {
			printf(", expected %ld\n", (long)(2000000000L));
			return 1;
		}
		puts("");
	}
	return 0;
}
