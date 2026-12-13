#include <stdio.h>

int main(void) {
    for (int i = 0; i < 256; i++) {
        unsigned char byte = (unsigned char)i;
        printf("%d ", (signed char)byte);
    }
}
