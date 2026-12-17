from collections import defaultdict


def flight_log(tickets):
    hops = defaultdict(list)
    for t in sorted(tickets, reverse=True):
        a, b = t.split("-")
        hops[a].append(b)
    route, stack = [], ["HOM"]
    while stack:
        if hops[stack[-1]]:
            stack.append(hops[stack[-1]].pop())
        else:
            route.append(stack.pop())
    return route[::-1]
