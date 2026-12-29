#!/usr/bin/env python3
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CATALOGS = ROOT / "data/localization"
TEMPLATE = CATALOGS / "en-US.pot"
LANGUAGES = ROOT / "src/localization/languages.rs"
SHARED = ROOT / "modules/XylarBlox.Localization/lang"
READY_SHARE = 0.8
LANGUAGE_NAME = "Your language's name, as its speakers write it"
TRANSLATABLE_TEXT = re.compile(
    r'(?<!\w)(?:tr|translatable|tr_format!)\(\s*"((?:[^"\\]|\\.)*)"', re.DOTALL
)
CONTINUED_LINE = re.compile(r"\\\n\s*")
PLACEHOLDER = re.compile(r"\{\w+\}")
ENTRY = re.compile(r'^msgid ((?:".*"\n)+)msgstr ((?:".*"(?:\n|\Z))+)', re.MULTILINE)
HEADER = r"""msgid ""
msgstr ""
"Project-Id-Version: ProBlox\n"
"Report-Msgid-Bugs-To: https://github.com/jakedev2/ProBlox/issues\n"
"MIME-Version: 1.0\n"
"Content-Type: text/plain; charset=UTF-8\n"
"Content-Transfer-Encoding: 8bit\n"
"""


def texts_by_source():
    texts = {}
    for path in sorted((ROOT / "src").rglob("*.rs")):
        source = path.read_text(encoding="utf-8")
        if path.name == "localization.rs":
            source = source.split("#[cfg(test)]")[0]
        for match in TRANSLATABLE_TEXT.finditer(source):
            text = CONTINUED_LINE.sub("", match[1])
            files = texts.setdefault(text, [])
            name = path.relative_to(ROOT).as_posix()
            if name not in files:
                files.append(name)
    return texts


def template():
    entries = [HEADER, f'#. For example: Italiano\nmsgid "{LANGUAGE_NAME}"\nmsgstr ""\n']
    for text, files in texts_by_source().items():
        references = "".join(f"#: {name}\n" for name in files)
        entries.append(f'{references}msgid "{text}"\nmsgstr ""\n')
    return "\n".join(entries)


def joined(lines):
    return "".join(line[1:-1] for line in lines.strip().split("\n"))


def translations_in(catalog):
    texts = {joined(source): joined(text) for source, text in ENTRY.findall(catalog)}
    texts.pop("", None)
    return texts


def without_broken_placeholders(catalog, code):
    def checked(match):
        source, text = joined(match[1]), joined(match[2])
        if not text or not source:
            return match[0]
        if set(PLACEHOLDER.findall(source)) == set(PLACEHOLDER.findall(text)):
            return match[0]
        print(f"{code}: left in English, its {{names}} don't match: {source}")
        return f'msgid {match[1]}msgstr ""\n'

    return ENTRY.sub(checked, catalog)


def share_translated(catalog):
    known = translations_in(catalog)
    wanted = translations_in(template())
    return sum(bool(known.get(text)) for text in wanted) / len(wanted)


def languages():
    entries = ""
    for path in sorted(CATALOGS.glob("*.po")):
        name = translations_in(path.read_text(encoding="utf-8"))[LANGUAGE_NAME]
        entries += f"""    Language {{
        code: "{path.stem}",
        name: "{name}",
        translations: include_str!("../../data/localization/{path.name}"),
    }},
"""
    return f"""use super::Language;

pub const LANGUAGES: &[Language] = &[
    Language {{
        code: "en-US",
        name: "English",
        translations: "",
    }},
{entries}];
"""


def import_ready_languages(directory):
    for path in sorted(directory.glob("*.po")):
        catalog = path.read_text(encoding="utf-8").replace("\r\n", "\n")
        catalog = catalog.replace("XylarBloxHQ/XylarBlox/issues", "jakedev2/ProBlox/issues")
        catalog = re.sub(r"\bXylarBlox\b(?!\.Localization)", "ProBlox", catalog)
        catalog = without_broken_placeholders(catalog, path.stem)
        share = share_translated(catalog)
        is_named = bool(translations_in(catalog).get(LANGUAGE_NAME))
        if share >= READY_SHARE and is_named:
            (CATALOGS / path.name).write_text(catalog, encoding="utf-8")
        state = "added" if share >= READY_SHARE and is_named else "not ready"
        print(f"{path.stem}: {share:.0%} translated, {state}")


def write_generated_files():
    TEMPLATE.write_text(template(), encoding="utf-8")
    LANGUAGES.write_text(languages(), encoding="utf-8")


match sys.argv[1:]:
    case []:
        write_generated_files()
    case ["--check"]:
        if (
            TEMPLATE.read_text(encoding="utf-8") != template()
            or LANGUAGES.read_text(encoding="utf-8") != languages()
        ):
            sys.exit("Run build/localization.py: the translation files are out of date")
    case ["--sync"]:
        if not SHARED.is_dir():
            sys.exit("Run git submodule update --init first")
        import_ready_languages(SHARED)
        write_generated_files()
        (SHARED / TEMPLATE.name).write_text(template(), encoding="utf-8")
    case _:
        sys.exit("Usage: build/localization.py [--check | --sync]")
