#include <stdio.h>
#include <stdlib.h>

long add(long a, long b);

int main(void) {
	{
		long got = (long)add(2L, 3L);
		printf("add(%ld, %ld) = %ld", 2L, 3L, got);
		if (got != (long)(5L)) {
			printf(", expected %ld\n", (long)(5L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)add(-7L, 7L);
		printf("add(%ld, %ld) = %ld", -7L, 7L, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)add(1000000000000L, 234L);
		printf("add(%ld, %ld) = %ld", 1000000000000L, 234L, got);
		if (got != (long)(1000000000234L)) {
			printf(", expected %ld\n", (long)(1000000000234L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)add(-5L, -6L);
		printf("add(%ld, %ld) = %ld", -5L, -6L, got);
		if (got != (long)(-11L)) {
			printf(", expected %ld\n", (long)(-11L));
			return 1;
		}
		puts("");
	}
	return 0;
}
