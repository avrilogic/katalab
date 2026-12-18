#include <stdio.h>
#include <stdlib.h>

long sign(long x);

int main(void) {
	{
		long got = (long)sign(5L);
		printf("sign(%ld) = %ld", 5L, got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)sign(-5L);
		printf("sign(%ld) = %ld", -5L, got);
		if (got != (long)(-1L)) {
			printf(", expected %ld\n", (long)(-1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)sign(0L);
		printf("sign(%ld) = %ld", 0L, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)sign(-9223372036854775807L);
		printf("sign(%ld) = %ld", -9223372036854775807L, got);
		if (got != (long)(-1L)) {
			printf(", expected %ld\n", (long)(-1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)sign(9223372036854775807L);
		printf("sign(%ld) = %ld", 9223372036854775807L, got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	return 0;
}
