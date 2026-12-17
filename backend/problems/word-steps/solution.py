from string import ascii_lowercase


def fewest_moves(start, goal, words):
    if start == goal:
        return 0
    left = set(words)
    if goal not in left:
        return -1
    left.discard(start)
    level, moves = [start], 0
    while level:
        moves += 1
        following = []
        for word in level:
            for i in range(len(word)):
                for ch in ascii_lowercase:
                    step = word[:i] + ch + word[i + 1:]
                    if step in left:
                        if step == goal:
                            return moves
                        left.discard(step)
                        following.append(step)
        level = following
    return -1
