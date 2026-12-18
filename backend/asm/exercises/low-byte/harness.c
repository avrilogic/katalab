#include <stdio.h>

long low_byte(long x);

int main(void) {
	{
		long got = (long)low_byte(0x1234L);
		printf("low_byte(%ld) = %ld", 0x1234L, got);
		if (got != (long)(0x34L)) {
			printf(", expected %ld\n", (long)(0x34L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)low_byte(255L);
		printf("low_byte(%ld) = %ld", 255L, got);
		if (got != (long)(255L)) {
			printf(", expected %ld\n", (long)(255L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)low_byte(256L);
		printf("low_byte(%ld) = %ld", 256L, got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)low_byte(-1L);
		printf("low_byte(%ld) = %ld", -1L, got);
		if (got != (long)(255L)) {
			printf(", expected %ld\n", (long)(255L));
			return 1;
		}
		puts("");
	}
	return 0;
}
