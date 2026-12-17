LETTERS = ["", "ae", "bcd", "fgh", "io", "jkl", "mn", "pqr", "stu", "vwxyz"]


def pager_words(digits):
    if not digits:
        return []
    out, word = [], []

    def spell(i):
        if i == len(digits):
            out.append("".join(word))
            return
        for ch in LETTERS[int(digits[i])]:
            word.append(ch)
            spell(i + 1)
            word.pop()

    spell(0)
    return out
