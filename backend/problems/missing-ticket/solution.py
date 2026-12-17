def missing_ticket(tickets):
    x = len(tickets)
    for i, t in enumerate(tickets):
        x ^= i ^ t
    return x
