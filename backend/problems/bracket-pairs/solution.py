def nested_strings(n):
    out, chars = [], []

    def extend(opened, closed):
        if closed == n:
            out.append("".join(chars))
            return
        if opened < n:
            chars.append("(")
            extend(opened + 1, closed)
            chars.pop()
        if closed < opened:
            chars.append(")")
            extend(opened, closed + 1)
            chars.pop()

    extend(0, 0)
    return out
