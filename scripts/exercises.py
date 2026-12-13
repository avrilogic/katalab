"""Takes the exercises over from their collections.

    python scripts/exercises.py <folder>

<folder> gets a checkout of each collection at the commit below, unless it is
there already. backend/exercises/<course>/ is written anew. The files of the
exercises stay as they are; course.json holds order, hints and how to check.
A newer version: change the commit, run it, run the runner's tests.
"""
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "backend" / "exercises"
RUSTLINGS = ("https://github.com/rust-lang/rustlings", "e636ebeffee74f77b0bb1d6efa6e3f530447fa51")
CLINGS = ("https://github.com/a-hariti/clings", "d808a051d22fb96c332f47e486b063f26595bead")


def checkout(base, name, source):
    url, commit = source
    target = base / name
    if not target.exists():
        subprocess.run(["git", "init", "-q", str(target)], check=True)
        git = ["git", "-C", str(target), "-c", "core.autocrlf=false"]
        subprocess.run([*git, "fetch", "-q", "--depth", "1", url, commit], check=True)
        subprocess.run([*git, "checkout", "-q", "FETCH_HEAD"], check=True)
    return target


def title(folder):
    """11_pointers -> Pointers"""
    words = re.sub(r"^\d+_", "", folder).replace("_", " ")
    return words[:1].upper() + words[1:]


class Course:
    def __init__(self, id, suffix, **about):
        self.dir, self.suffix = OUT / id, suffix
        shutil.rmtree(self.dir, ignore_errors=True)
        self.about = {"id": id, **about, "lessons": []}

    def lesson(self, id, name, readme):
        self.copy(readme, f"{id}/README.md")
        self.about["lessons"].append({"id": id, "name": name, "exercises": []})

    def exercise(self, id, name, source, solution, **how):
        """id is unique in the course and must never change: saved work hangs on it."""
        lesson = self.about["lessons"][-1]
        self.copy(source, f"{lesson['id']}/{name}{self.suffix}")
        self.copy(solution, f"{lesson['id']}/{name}.solution{self.suffix}")
        lesson["exercises"].append({"id": id, "name": name, **{k: v for k, v in how.items() if v}})

    def copy(self, source, target):
        path = self.dir / target
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(source.read_bytes().replace(b"\r\n", b"\n"))

    def write(self):
        text = json.dumps(self.about, indent="\t", ensure_ascii=False) + "\n"
        (self.dir / "course.json").write_text(text, encoding="utf-8", newline="\n")
        print(self.about["id"], sum(len(l["exercises"]) for l in self.about["lessons"]), "exercises")


def rustlings(src):
    c = Course(
        "rustlings", ".rs", name="Rustlings", language="rust",
        description="Small exercises to get used to reading and writing Rust. Fix what the compiler and the tests complain about.",
        origin=RUSTLINGS[0], license="MIT", credits="The Rustlings contributors",
    )
    c.copy(src / "LICENSE", "LICENSE")
    info = tomllib.loads((src / "info.toml").read_text(encoding="utf-8"))
    last = None
    for e in info["exercises"]:
        folder, name = e["dir"], e["name"]
        if folder == "quizzes":
            # They stand between the lessons, each one on its own.
            c.lesson(name, f"Quiz {name.removeprefix('quiz')}", src / "exercises" / folder / "README.md")
        elif folder != last:
            c.lesson(folder, title(folder), src / "exercises" / folder / "README.md")
        last = folder
        files = e.get("input_files", [])
        for f in files:
            c.copy(src / "exercises" / folder / f, f"{folder}/{f}")
        c.exercise(
            name, name, src / "exercises" / folder / f"{name}.rs", src / "solutions" / folder / f"{name}.rs",
            hint=e["hint"].strip(), has_tests=e.get("test", True), strict_lints=e.get("strict_clippy", False),
            files=files, solved_as_is=e.get("skip_check_unsolved", False),
        )
    c.write()


# What is wrong in the collection itself, as of the commit above.
CLINGS_LEFT_OUT = {
    # The task is to change a header, not the source. And as the source
    # includes it only once, the original already works.
    "22_preprocessor/include_guards",
}
CLINGS_SOLVED_AS_IS = {"00_intro/start", "17_realloc/flexible_array", "21_macros/syntax"}
# With gcc the solution has a warning that clang does not know.
CLINGS_RELAX = {"24_unions_bitfields/bitmasks": ["sign-conversion"]}


def clings(src):
    c = Course(
        "clings", ".c", name="Clings", language="c",
        description="Small exercises to get used to reading and writing C, from the first variable to undefined behaviour.",
        origin=CLINGS[0], license="MIT", credits="a-hariti",
    )
    last = None
    for e in json.loads((src / "exercises.json").read_text(encoding="utf-8")):
        if e["name"] in CLINGS_LEFT_OUT:
            continue
        folder, name = e["name"].split("/")
        if folder != last:
            c.lesson(folder, title(folder), src / "exercises" / folder / "README.md")
        last = folder
        source = src / e["path"]
        c.exercise(
            e["name"], name, source, src / "solutions" / source.relative_to(src / "exercises"),
            description=e["description"], solved_as_is=e["name"] in CLINGS_SOLVED_AS_IS,
            relax=[f.removeprefix("-Wno-") for f in e.get("cflags", [])] + CLINGS_RELAX.get(e["name"], []),
        )
    c.write()
    shutil.copyfile(src / "include" / "clings.h", ROOT / "docker" / "sandbox-host" / "clings.h")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    base = pathlib.Path(sys.argv[1])
    base.mkdir(parents=True, exist_ok=True)
    rustlings(checkout(base, "rustlings", RUSTLINGS))
    clings(checkout(base, "clings", CLINGS))
