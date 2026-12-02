"""Gives a language the source text as its approved translation for strings that need no translating.

For en-GB almost every string is the same in British English, and names such as Laravel or API are the same in every language.
Strings without a translation keep showing as missing in Crowdin even though the exported file already falls back to the
source text, which hides the strings that really are missing. Only visible strings are filled (a hidden duplicate takes the
translation of its master), and the Laravel vendor files that are never downloaded are skipped.

Usage: crowdin_fill_translations.py dry-run|apply LANGUAGE [IDENTIFIER_REGEX]
  (CROWDIN_PROJECT_ID and CROWDIN_PERSONAL_TOKEN in the environment)
"""

import json
import os
import re
import sys
import urllib.error
import urllib.request
from collections import Counter

API = "https://api.crowdin.com/api/v2"
PROJECT = os.environ["CROWDIN_PROJECT_ID"]
TOKEN = os.environ["CROWDIN_PERSONAL_TOKEN"]
MODE, LANGUAGE = sys.argv[1], sys.argv[2]
ONLY = re.compile(sys.argv[3]) if len(sys.argv) > 3 and sys.argv[3] else None
VENDOR = {"validation.php", "actions.php", "auth.php"}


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


files = {file["id"]: file["name"] for file in paged(f"/projects/{PROJECT}/files")}
croql = f'count of translations where (language = @language:"{LANGUAGE}") = 0'
untranslated = list(paged(f"/projects/{PROJECT}/strings?croql={urllib.request.quote(croql)}"))

todo = [
    string
    for string in untranslated
    if not string.get("isHidden")
    and not string.get("hasPlurals")
    and files.get(string["fileId"]) not in VENDOR
    and (ONLY is None or ONLY.search(string["identifier"]))
]

print(f"{LANGUAGE}: {len(untranslated)} strings without a translation, {len(todo)} to fill")
for name, count in Counter(files.get(string["fileId"], "?") for string in todo).most_common():
    print(f"  {name}: {count}")

if MODE != "apply":
    for string in todo:
        print(f"  [{string['id']}] {string['identifier']} | {string['text'][:80]}")
    print("\nDry run: nothing changed.")
    sys.exit(0)

for string in todo:
    translation = request(
        "POST",
        f"/projects/{PROJECT}/translations",
        {"stringId": string["id"], "languageId": LANGUAGE, "text": string["text"]},
    )["data"]
    request("POST", f"/projects/{PROJECT}/approvals", {"translationId": translation["id"]})

print(f"Filled and approved {len(todo)} strings.")
