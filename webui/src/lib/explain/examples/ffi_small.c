#include <stdint.h>

struct point {
    int32_t x, y;
};

int32_t sum(struct point p) {
    return p.x + p.y;
}
