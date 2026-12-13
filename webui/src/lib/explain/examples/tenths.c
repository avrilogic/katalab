#include <stdint.h>
#include <stdio.h>
#include <string.h>

static void show(const char *name, double x) {
    uint64_t bits;
    memcpy(&bits, &x, sizeof bits);
    printf("%s %016llx %.55g\n", name, (unsigned long long)bits, x);
}

static void show_float(const char *name, float x) {
    uint32_t bits;
    memcpy(&bits, &x, sizeof bits);
    printf("%s %08x %.55g\n", name, bits, x);
}

int main(void) {
    double a = 0.1, b = 0.2;
    show("double a", a);
    show("double b", b);
    show("double a+b", a + b);
    show("double 0.3", 0.3);
    printf("double equal %d\n", a + b == 0.3);

    float c = 0.1f, d = 0.2f;
    show_float("float a", c);
    show_float("float b", d);
    show_float("float a+b", c + d);
    show_float("float 0.3", 0.3f);
    printf("float equal %d\n", c + d == 0.3f);
}
