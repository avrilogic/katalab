volatile int flag;

void wait_flag(void) {
    while (!flag) {
    }
}
