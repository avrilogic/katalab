def can_cross(stones):
    far = 0
    for i, s in enumerate(stones):
        if i > far:
            return False
        far = max(far, i + s)
    return True
