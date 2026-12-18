#include <stdio.h>
#include <stdlib.h>

long length(const char *text);

int main(void) {
	{
		long got = (long)length("KataLab");
		printf("length(\"%s\") = %ld", "KataLab", got);
		if (got != (long)(7L)) {
			printf(", expected %ld\n", (long)(7L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)length("");
		printf("length(\"%s\") = %ld", "", got);
		if (got != (long)(0L)) {
			printf(", expected %ld\n", (long)(0L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)length("a");
		printf("length(\"%s\") = %ld", "a", got);
		if (got != (long)(1L)) {
			printf(", expected %ld\n", (long)(1L));
			return 1;
		}
		puts("");
	}
	{
		long got = (long)length("with spaces and a dot.");
		printf("length(\"%s\") = %ld", "with spaces and a dot.", got);
		if (got != (long)(22L)) {
			printf(", expected %ld\n", (long)(22L));
			return 1;
		}
		puts("");
	}
	return 0;
}
