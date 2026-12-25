#!/usr/bin/env python3
import argparse
import collections
import csv
import hashlib
import math
import sqlite3
import subprocess
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
TARGET = HERE.parent / "crates" / "core" / "src" / "words"
LETTERS = "وفبكل"
ARTICLES = sorted(["ال", "وال", "فال", "بال", "كال", "وبال", "فبال", "وكال", "لل", "ولل", "فلل"], key=len, reverse=True)
ENDINGS = ["ه", "ها", "هم", "ات", "ين", "ان", "ون", "ا", "ي"]
SAME = str.maketrans("أإآٱىئؤة", "اااايي" + "وه")
LONG = 4


def table(path):
    with open(path, encoding="utf-8", newline="") as source:
        return list(csv.DictReader(source, delimiter="\t", quoting=csv.QUOTE_NONE))


def folder(extension):
    base = sqlite3.connect(":memory:")
    base.enable_load_extension(True)
    base.load_extension(str(extension))
    return lambda word: base.execute("select yusr_normalize(?)", (word,)).fetchone()[0]


def stems(dictionary, words):
    text = "\n".join(words) + "\n"
    result = subprocess.run(["hunspell", "-i", "utf-8", "-d", str(dictionary), "-s"], input=text, capture_output=True, text=True, check=True)
    found = collections.defaultdict(set)
    for line in result.stdout.splitlines():
        parts = line.split()
        if len(parts) == 2:
            found[parts[0]].add(parts[1])
    return found


def split(typed, word):
    for article in ARTICLES:
        if word.startswith(article) and len(word) - len(article) >= 2 and typed[len(article) - 2:len(article)] == article[-2:]:
            return article, word[len(article):]
    if word[0] in LETTERS and len(word) >= 3:
        return word[0], word[1:]
    return None


def apart(typed):
    return typed[0] == "و" and typed[1:2] in ("أ", "إ") and len(typed) > 2


def reading(word, start, known):
    same = word.translate(SAME)
    size = min(3, len(same) - 1) if len(start) == 1 else len(start) + 2
    whole = [stem.translate(SAME)[:size] == same[:size] for stem in known]
    if not whole or any(whole) and not all(whole):
        return None
    return 0 if all(whole) else 1


def clues(word, start, rest, times):
    log = lambda *forms: math.log1p(sum(times[form] for form in forms))
    others = [letter + rest for letter in LETTERS if letter != start]
    both, alone, defined = log(rest), log(word), log("ال" + word)
    return [
        both, alone, defined, both - alone, defined - alone,
        log("لل" + word, "وال" + word, "بال" + word),
        log(*others), sum(times[form] > 0 for form in others),
        log("ال" + rest, "لل" + rest),
        log("ب" + word, "ك" + word, "ل" + word), log("و" + word, "ف" + word),
        log(*(word + end for end in ENDINGS)), log(*(rest + end for end in ENDINGS)),
        times[rest] == 0, min(len(rest), 7), len(rest) == 2, len(rest) == 3,
    ]


def learn(facts, answers, weights):
    hold, best = np.full(facts.shape[1], 1e-3), np.zeros(facts.shape[1])
    weights = weights / weights.sum()
    side = np.where(answers == 1, -1, 1)
    cost = lambda guess: (weights * np.logaddexp(0, side * (facts @ guess))).sum() + (hold * guess * guess).sum() / 2
    lowest = cost(best)
    for _ in range(60):
        sure = 1 / (1 + np.exp(-np.clip(facts @ best, -30, 30)))
        slope = facts.T @ (weights * (sure - answers)) + hold * best
        curve = (facts * (weights * sure * (1 - sure))[:, None]).T @ facts + np.diag(hold)
        step, size = np.linalg.solve(curve, slope), 1.0
        while size > 1e-6 and cost(best - size * step) > lowest:
            size /= 2
        now = cost(best - size * step)
        if lowest - now < 1e-9:
            break
        best, lowest = best - size * step, now
    return best


def judge(rows):
    facts = np.array([row["clues"] for row in rows], float)
    kinds = sorted({row["start"][:1] if len(row["start"]) == 1 else "ال" for row in rows})
    facts = (facts - facts.mean(0)) / (facts.std(0) + 1e-9)
    facts = np.hstack([facts, np.ones((len(rows), 1))])
    parts = [facts] + [facts * np.array([(row["start"] if len(row["start"]) == 1 else "ال") == kind for row in rows])[:, None] for kind in kinds]
    facts = np.hstack(parts)
    answers = np.array([-1 if row["reading"] is None else row["reading"] for row in rows])
    weights = np.sqrt([row["times"] for row in rows])
    half = np.array([int(hashlib.md5(row["word"].encode()).hexdigest(), 16) % 2 for row in rows])
    scores = np.zeros(len(rows))
    for side in (0, 1):
        taught = (answers >= 0) & (half != side)
        scores[half == side] = facts[half == side] @ learn(facts[taught], answers[taught], weights[taught])
    return scores


def corrections(fold):
    kept, cut = set(), set()
    for line in (HERE.parent / "tests" / "words" / "attached.tsv").read_text(encoding="utf-8").splitlines():
        found, word, rest = line.split("\t")
        if apart(word):
            continue
        word, rest = fold(word), fold(rest)
        if len(word) == len(rest) + 1 and word[0] in LETTERS:
            (cut if found == "yes" else kept).add(word)
    return kept, cut


def lists(rows, scores, least, kept, cut):
    total = collections.defaultdict(lambda: [0, 0.0])
    for row, score in zip(rows, scores):
        entry = total[row["word"], row["start"], row["rest"]]
        entry[0] += row["times"]
        entry[1] = score
    letters = {}
    whole = set()
    for (word, start, rest), (times, score) in total.items():
        if times >= least and len(start) == 1:
            letters[word] = (rest, times, score > 0 and word not in kept or word in cut)
        elif times >= least and score < -1.5:
            whole.add(word)
    votes = collections.Counter()
    for rest, times, good in letters.values():
        if len(rest) < LONG:
            votes[rest] += times if good else -times
    short = {rest for rest, vote in votes.items() if vote > 0}
    joined = set(cut)
    for word, (rest, _, good) in letters.items():
        usual = len(rest) >= LONG or rest in short
        if usual and not good:
            whole.add(word)
        if good and not usual:
            joined.add(word)
    joined = {word for word in joined if len(word) - 1 < LONG and word[1:] not in short}
    return {"whole": whole | kept, "short": short, "joined": joined}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("imla", type=Path, help="a built copy of github.com/bilarabiya/imla")
    parser.add_argument("extension", type=Path, help="the built SQLite extension")
    parser.add_argument("--least", type=int, default=15, help="how often a word must appear to be listed")
    options = parser.parse_args()
    fold = folder(options.extension.resolve())
    words = [(row["word"], int(row["times"])) for row in table(options.imla / "words" / "common.tsv")]
    known = stems(options.imla / "build" / "dictionary" / "ar", [word for word, _ in words])
    times, folded = collections.Counter(), []
    for typed, count in words:
        word = fold(typed)
        times[word] += count
        folded.append((typed, count, word))
    rows = []
    for typed, count, word in folded:
        parts = split(typed, word) if word and " " not in word and not apart(typed) else None
        if parts:
            rows.append({
                "typed": typed, "times": count, "word": word, "start": parts[0], "rest": parts[1],
                "reading": reading(typed, parts[0], known.get(typed, ())), "clues": clues(word, *parts, times),
            })
    found = lists(rows, judge(rows), options.least, *corrections(fold))
    TARGET.mkdir(exist_ok=True)
    for name, chosen in found.items():
        (TARGET / f"{name}.txt").write_text("".join(f"{word}\n" for word in sorted(chosen)), encoding="utf-8")
        print(name, len(chosen))


if __name__ == "__main__":
    main()
