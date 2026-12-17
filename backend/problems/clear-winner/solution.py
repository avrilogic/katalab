def clear_winner(ballots):
    candidate, lead = -1, 0
    for b in ballots:
        if lead == 0:
            candidate = b
        lead += 1 if b == candidate else -1
    votes = sum(1 for b in ballots if b == candidate)
    return candidate if 2 * votes > len(ballots) else -1
