def tidy_path(path):
    folders = []
    for part in path.split("/"):
        if part in ("", "."):
            continue
        if part == "..":
            if folders:
                folders.pop()
        else:
            folders.append(part)
    return "/" + "/".join(folders)
