"""Copies the translator context of the old PHP strings to the ICU JSON strings that replace them.

The PHP strings (array['maintenanceMode']['heading'] in global.php) carry hand-written notes for translators. The JSON strings
(global.maintenanceMode.heading) only get an automatic "global -> maintenanceMode -> heading". Strings are matched on the file
name and the key path. The notes are rewritten for the new syntax: <1/> becomes <t1></t1>, <1>..</1> becomes <t1>..</t1> and
:name becomes {name} where the new source text has that placeholder.

Screenshot tags (the highlighted strings) of the PHP strings are reported, and with apply copied to the JSON strings.

Usage: crowdin_copy_context.py dry-run|apply   (CROWDIN_PROJECT_ID and CROWDIN_PERSONAL_TOKEN in the environment)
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
APPLY = sys.argv[1:] == ["apply"]


def request(method, path, body=None):
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(
        API + path,
        data=data,
        method=method,
        headers={"Authorization": f"Bearer {TOKEN}", "Content-Type": "application/json"},
    )
    try:
        with urllib.request.urlopen(req) as response:
            payload = response.read()
            return json.loads(payload) if payload else None
    except urllib.error.HTTPError as error:
        sys.exit(f"{method} {path}: HTTP {error.code} {error.read().decode()[:600]}")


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

def inside_image(position, size):
    """The API rejects a box that reaches outside the image, which the editor allows: cut it at the edges. None: nothing is left."""
    x, y, width, height = (position[key] for key in ("x", "y", "width", "height"))
    width, height = width + min(x, 0), height + min(y, 0)
    x, y = max(x, 0), max(y, 0)

    if size:
        width, height = min(width, size["width"] - x), min(height, size["height"] - y)

    return {"x": x, "y": y, "width": width, "height": height} if width >= 1 and height >= 1 else None


def check_screenshots():
    """Do the screenshot tags (the highlighted strings) of the PHP strings have a JSON counterpart? With apply, adds them."""
    print("\n--- Screenshots")
    screenshots = list(paged(f"/projects/{PROJECT}/screenshots"))

    counterpart = {
        old["id"]: json_strings[key]["id"] for key, old in php.items() if key in json_strings
    }
    plans = []
    sizes = {screenshot["id"]: screenshot.get("size") for screenshot in screenshots}
    total = movable = already = 0

    print(f"{len(screenshots)} screenshots")
    for screenshot in screenshots:
        tags = list(paged(f"/projects/{PROJECT}/screenshots/{screenshot['id']}/tags"))

        tagged = {tag["stringId"] for tag in tags}
        on_php = [tag for tag in tags if tag["stringId"] in counterpart]
        missing = [tag for tag in on_php if counterpart[tag["stringId"]] not in tagged]
        total += len(tags)
        movable += len(on_php)
        already += len(on_php) - len(missing)
        print(
            f"  [{screenshot['id']}] {screenshot.get('name')}: {len(tags)} tags, {len(on_php)} on PHP strings "
            f"with a JSON counterpart, {len(missing)} to add"
        )

        if missing:
            plans.append((screenshot["id"], tags, missing))

    print(f"Total {total} tags, {movable} on strings with a counterpart, {already} of those already on the JSON string.")

    if not APPLY:
        return

    # Writing replaces the tags of a screenshot, so the existing ones are sent along with the new ones. Smallest first, and
    # every screenshot is read back: a surprise in how the API behaves then shows on one tiny screenshot, and the run stops.
    for screenshot_id, tags, missing in sorted(plans, key=lambda plan: len(plan[1])):
        size = sizes.get(screenshot_id)
        existing = [(tag["stringId"], inside_image(tag["position"], size)) for tag in tags]

        if any(position is None for _, position in existing):
            print(f"  [{screenshot_id}] skipped: it has a tag outside the image, which the API cannot store again")
            continue

        added = [(counterpart[tag["stringId"]], inside_image(tag["position"], size)) for tag in missing]
        wanted = [{"stringId": string_id, "position": position} for string_id, position in existing + added if position]
        print(f"  [{screenshot_id}] before: {json.dumps([{'stringId': t['stringId'], 'position': t['position']} for t in tags])}")
        request("PUT", f"/projects/{PROJECT}/screenshots/{screenshot_id}/tags", wanted)

        after = list(paged(f"/projects/{PROJECT}/screenshots/{screenshot_id}/tags"))
        if len(after) != len(wanted):
            sys.exit(f"Screenshot {screenshot_id}: expected {len(wanted)} tags after the update, found {len(after)}. Stopping.")

        print(f"  [{screenshot_id}] now {len(after)} tags")


check_screenshots()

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
