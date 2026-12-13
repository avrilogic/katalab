#include <stdio.h>

int main(void) {
    char c = (char)0xFF;  /* a byte of a file */
    puts(c == EOF ? "end of the file" : "a byte");
}
