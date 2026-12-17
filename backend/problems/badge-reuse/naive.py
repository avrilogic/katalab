def has_repeat(badges):
    for i in range(len(badges)):
        for j in range(i + 1, len(badges)):
            if badges[i] == badges[j]:
                return True
    return False
