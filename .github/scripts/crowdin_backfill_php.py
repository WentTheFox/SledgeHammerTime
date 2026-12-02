"""Copies translations of the ICU JSON strings back to the old PHP strings that have none.

main's PHP site is still built from the PHP strings. Translations made for the Rust app only exist on the JSON strings, so the
PHP files keep the English text for them. The PHP strings are matched to the JSON strings by file name and key path, and the
markup is converted back to the PHP syntax: <t1>..</t1> becomes <1>..</1>, <t1></t1> becomes <1/> and {name} becomes :name
where the PHP source has that placeholder. Plurals and anything that does not convert cleanly are listed and left alone.

Usage: crowdin_backfill_php.py dry-run|apply LANGUAGE  (CROWDIN_PROJECT_ID and CROWDIN_PERSONAL_TOKEN in the environment)
"""

import json
import os
import re
import sys
import urllib.error
import urllib.request

API = "https://api.crowdin.com/api/v2"
PROJECT = os.environ["CROWDIN_PROJECT_ID"]
TOKEN = os.environ["CROWDIN_PERSONAL_TOKEN"]
MODE, LANGUAGE = sys.argv[1], sys.argv[2]
VENDOR = {"validation.php", "actions.php", "auth.php"}
KEY = re.compile(r"\[(?:'([^']*)'|\"([^\"]*)\"|(\d+))\]")


def request(method, path, body=None):
    req = urllib.request.Request(
        API + path,
        data=json.dumps(body).encode() if body is not None else None,
        method=method,
        headers={"Authorization": f"Bearer {TOKEN}", "Content-Type": "application/json"},
    )
    try:
        with urllib.request.urlopen(req) as response:
            payload = response.read()
            return json.loads(payload) if payload else None
    except urllib.error.HTTPError as error:
        sys.exit(f"{method} {path}: HTTP {error.code} {error.read().decode()[:500]}")


def paged(path):
    offset = 0
    while True:
        page = request("GET", f"{path}{'&' if '?' in path else '?'}limit=500&offset={offset}")["data"]
        yield from (item["data"] for item in page)
        if len(page) < 500:
            return
        offset += 500


def to_php(text, php_source):
    text = re.sub(r"<t(\d+)></t\1>", r"<\1/>", text)
    text = re.sub(r"<t(\d+)>(.*?)</t\1>", r"<\1>\2</\1>", text)
    return re.sub(r"\{(\w+)\}", lambda m: ":" + m[1] if ":" + m[1] in php_source else m[0], text)


files = {file["id"]: file["name"] for file in paged(f"/projects/{PROJECT}/files")}
strings = list(paged(f"/projects/{PROJECT}/strings"))
translated = {item["stringId"]: item["text"] for item in paged(f"/projects/{PROJECT}/languages/{LANGUAGE}/translations")}

php, json_strings = {}, {}
for string in strings:
    name = files.get(string["fileId"], "")
    if name.endswith(".php") and string["identifier"].startswith("array["):
        keys = [a or b or c for a, b, c in KEY.findall(string["identifier"])]
        php[f"{name[:-4]}.{'.'.join(keys)}"] = string
    elif name.endswith(".json"):
        json_strings[string["identifier"]] = string

plan, skipped = [], []
for key, old in sorted(php.items()):
    if old["id"] in translated or files[old["fileId"]] in VENDOR or old.get("isHidden") or old.get("hasPlurals"):
        continue

    new = json_strings.get(key)
    text = translated.get(new["id"]) if new else None

    if not text or text == new["text"]:
        continue

    converted = to_php(text, old["text"])

    if "plural," in text or re.search(r"\{\w+\}|<t\d+", converted):
        skipped.append((key, text))
    else:
        plan.append((old["id"], key, converted))

print(f"{LANGUAGE}: {len(plan)} PHP strings to fill from their JSON counterpart, {len(skipped)} skipped")
for string_id, key, text in plan:
    print(f"  [{string_id}] {key} | {text[:90]}")
for key, text in skipped:
    print(f"  SKIPPED {key} | {text[:90]}")

if MODE != "apply":
    print("\nDry run: nothing changed.")
    sys.exit(0)

for string_id, _, text in plan:
    translation = request(
        "POST", f"/projects/{PROJECT}/translations", {"stringId": string_id, "languageId": LANGUAGE, "text": text}
    )["data"]
    request("POST", f"/projects/{PROJECT}/approvals", {"translationId": translation["id"]})

print(f"Filled and approved {len(plan)} strings.")
