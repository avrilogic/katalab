def count_blends(labels):
    return len({"".join(sorted(label)) for label in labels})
