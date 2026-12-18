#include <stdio.h>

long same(const char *a, const char *b);

int main(void) {
	{
		long got = (long)same("abc", "abc");
		printf("same(\"abc\", \"abc\") = %ld", got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)same("abc", "abd");
		printf("same(\"abc\", \"abd\") = %ld", got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)same("abc", "ab");
		printf("same(\"abc\", \"ab\") = %ld", got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)same("", "");
		printf("same(\"\", \"\") = %ld", got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)same("", "x");
		printf("same(\"\", \"x\") = %ld", got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	return 0;
}
