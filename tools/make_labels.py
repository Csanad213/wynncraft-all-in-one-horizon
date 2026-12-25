"""Names shared by the table builders."""
import re

PLAIN = {"manaRegen", "manaSteal", "lifeSteal", "poison"}


def label(key):
    raw = key.startswith("raw") or key.endswith("Raw") or key in PLAIN
    words = re.sub(r"([A-Z])", r" \1", re.sub(r"^raw|Raw$", "", key)).strip()
    return words[0].upper() + words[1:] + ("" if raw else " %")


def clean(name):
    return " ".join("".join(c for c in name if " " <= c <= "~").split())
