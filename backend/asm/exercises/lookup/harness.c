#include <stdio.h>

long hours(long day);

int main(void) {
	{
		long got = (long)hours(0L);
		printf("hours(%ld) = %ld", 0L, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)hours(3L);
		printf("hours(%ld) = %ld", 3L, got);
		if (got != (long)(8L)) {
			printf(", expected %ld\n", (long)(8L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)hours(6L);
		printf("hours(%ld) = %ld", 6L, got);
		if (got != (long)(4L)) {
			printf(", expected %ld\n", (long)(4L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)hours(7L);
		printf("hours(%ld) = %ld", 7L, got);
		if (got != (long)(-1L)) {
			printf(", expected %ld\n", (long)(-1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)hours(-1L);
		printf("hours(%ld) = %ld", -1L, got);
		if (got != (long)(-1L)) {
			printf(", expected %ld\n", (long)(-1L));
			return 1;
		}
		puts("");
	}
	return 0;
}
