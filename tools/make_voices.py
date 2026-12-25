"""Makes src/table_voices.rs from Voices of Wynn's sounds/sounds.json: python3 -I make_voices.py sounds.json out.rs

Only hashes of the lines are kept: the mod asks "which file is this line", never the other way round.
"""
import json
import re
import sys

EARLY = 20


def key(text):
    text = re.sub("[\"'‘’“”]", "", text.strip())
    return "".join(c.lower() if re.match("[A-Za-z0-9.]", c) else "" if c in "-*_ " else c.encode().hex() for c in text)


def digest(text):
    h = 0xCBF29CE484222325
    for b in text.encode():
        h = (h ^ b) * 0x100000001B3 % 2**64
    return f"{(h ^ h >> 44) & (2**44 - 1):x}"


def early(line):
    speaker, colon, rest = line.partition(": ")
    start = key(speaker) + "3a" + key(rest)[:EARLY]
    return start if colon and len(speaker) <= 40 and len(key(rest)) > EARLY else None


def main(source, out):
    rows = json.load(open(source))
    files, starts = {}, {}
    for row in rows:
        name = key(row["line"])
        if row.get("file") or name not in files:
            files[name] = row.get("file")
    for row in rows:
        start = early(row["line"])
        if start:
            starts.setdefault(start, set()).add(files[key(row["line"])])
    by_hash = {}
    for name, file in files.items():
        assert by_hash.setdefault(digest(name), name) == name, "two lines share a hash"
    begins = {file_: [] for file_ in files.values() if file_}
    for start, found in starts.items():
        if len(found) == 1 and None not in found:
            begins[next(iter(found))].append(digest(start))
    stems = {}
    for name, file in files.items():
        if file:
            stem, number = re.fullmatch(r"(.*?)(-\d+)?", file).groups()
            stems.setdefault(stem, []).append(f"{(number or '')[1:]}:{digest(name)}")
    for file, list_ in begins.items():
        stem, number = re.fullmatch(r"(.*?)(-\d+)?", file).groups()
        stems[stem] += [f"{(number or '')[1:]}~{d}" for d in list_]
    text = "\n".join(f"{stem}\t{' '.join(sorted(set(list_)))}" for stem, list_ in sorted(stems.items()))
    open(out, "w").write(f'pub const DATA: &str = r##"{text}\n"##;\n')
    print(len(files), "lines,", sum(map(bool, files.values())), "voiced,", sum(map(len, begins.values())), "known early")


main(*sys.argv[1:])
