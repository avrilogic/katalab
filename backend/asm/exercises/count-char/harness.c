#include <stdio.h>

long count(const char *text, long c);

int main(void) {
	{
		long got = (long)count("banana", 'a');
		printf("count(\"banana\", 'a') = %ld", got);
		if (got != (long)(3L)) {
			printf(", expected %ld\n", (long)(3L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)count("banana", 'z');
		printf("count(\"banana\", 'z') = %ld", got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)count("", 'a');
		printf("count(\"\", 'a') = %ld", got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)count("aaaa", 'a');
		printf("count(\"aaaa\", 'a') = %ld", got);
		if (got != (long)(4L)) {
			printf(", expected %ld\n", (long)(4L));
			return 1;
		}
		puts("");
	}
	return 0;
}
