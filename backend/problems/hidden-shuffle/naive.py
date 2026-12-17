def hides_shuffle(word, message):
    target = sorted(word)
    for i in range(len(message) - len(word) + 1):
        if sorted(message[i:i + len(word)]) == target:
            return True
    return False
