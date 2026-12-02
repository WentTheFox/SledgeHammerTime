"""Copies the translator context of the old PHP strings to the ICU JSON strings that replace them.

The PHP strings (array['maintenanceMode']['heading'] in global.php) carry hand-written notes for translators. The JSON strings
(global.maintenanceMode.heading) only get an automatic "global -> maintenanceMode -> heading". Strings are matched on the file
name and the key path. The notes are rewritten for the new syntax: <1/> becomes <t1></t1>, <1>..</1> becomes <t1>..</t1> and
:name becomes {name} where the new source text has that placeholder.

Usage: crowdin_copy_context.py dry-run|apply   (CROWDIN_PROJECT_ID and CROWDIN_PERSONAL_TOKEN in the environment)
"""

import json
import os
import re
import sys
import urllib.request

API = "https://api.crowdin.com/api/v2"
PROJECT = os.environ["CROWDIN_PROJECT_ID"]
TOKEN = os.environ["CROWDIN_PERSONAL_TOKEN"]
APPLY = sys.argv[1:] == ["apply"]


def request(method, path, body=None):
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(
        API + path,
        data=data,
        method=method,
        headers={"Authorization": f"Bearer {TOKEN}", "Content-Type": "application/json"},
    )
    with urllib.request.urlopen(req) as response:
        payload = response.read()
        return json.loads(payload) if payload else None


def paged(path):
    offset = 0
    while True:
        page = request("GET", f"{path}{'&' if '?' in path else '?'}limit=500&offset={offset}")["data"]
        yield from (item["data"] for item in page)
        if len(page) < 500:
            return
        offset += 500


files = {file["id"]: file["name"] for file in paged(f"/projects/{PROJECT}/files")}
strings = list(paged(f"/projects/{PROJECT}/strings"))

KEY = re.compile(r"\[(?:'([^']*)'|\"([^\"]*)\"|(\d+))\]")
PLACEHOLDER = re.compile(r":(\w+)")
TRIVIAL = re.compile(r"(array)?(\[[^\]]*\])+")

php = {}
json_strings = {}
for string in strings:
    name = files.get(string["fileId"], "")
    if name.endswith(".php") and string["identifier"].startswith("array["):
        keys = [a or b or c for a, b, c in KEY.findall(string["identifier"])]
        php[f"{name[:-4]}.{'.'.join(keys)}"] = string
    elif name.endswith(".json"):
        json_strings[string["identifier"]] = string


def custom_context(context):
    context = (context or "").strip()
    return "" if not context or TRIVIAL.fullmatch(context) else context


def modernise(context, new_text):
    context = re.sub(r"<(\d+)/>", r"<t\1></t\1>", context)
    context = re.sub(r"<(\d+)>(.*?)</\1>", r"<t\1>\2</t\1>", context)
    return PLACEHOLDER.sub(lambda m: "{%s}" % m[1] if "{%s" % m[1] in new_text else m[0], context)


changes, unmatched, kept = [], [], 0
for key, old in sorted(php.items()):
    note = custom_context(old.get("context"))
    if not note:
        continue

    new = json_strings.get(key)
    if new is None:
        unmatched.append((key, note))
        continue

    note = modernise(note, new["text"])
    current = (new.get("context") or "").strip()

    if current.startswith(note):
        kept += 1
        continue

    path = current if " -> " in current else ""
    changes.append((new["id"], key, note + (f"\n{path}" if path else "")))

print(f"PHP strings: {len(php)}, JSON strings: {len(json_strings)}")
print(f"with a note and a JSON counterpart: {len(changes) + kept} ({kept} already copied), without a counterpart: {len(unmatched)}")

for string_id, key, context in changes:
    print(f"\n[{string_id}] {key}\n  {context.replace(chr(10), chr(10) + '  ')}")

for key, note in unmatched:
    print(f"\nNO COUNTERPART: {key}\n  {note}")

if not APPLY:
    print("\nDry run: nothing changed. Run again with copy_context=apply.")
    sys.exit(0)

for start in range(0, len(changes), 50):
    request(
        "PATCH",
        f"/projects/{PROJECT}/strings",
        [
            {"op": "replace", "path": f"/{string_id}/context", "value": context}
            for string_id, _, context in changes[start : start + 50]
        ],
    )

print(f"\nUpdated the context of {len(changes)} strings.")
