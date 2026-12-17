def clear_winner(ballots):
    for b in ballots:
        votes = 0
        for other in ballots:
            if other == b:
                votes += 1
        if 2 * votes > len(ballots):
            return b
    return -1
