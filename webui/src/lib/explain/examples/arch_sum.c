long sum(const long *v, long n) {
    long total = 0;
    for (long i = 0; i < n; i++)
        total += v[i];
    return total;
}
