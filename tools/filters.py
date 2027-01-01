"""Turns EasyList and EasyPrivacy into the ad blocker package of Gennium, and writes its SHA-256 next to it.

    python tools/filters.py easylist.txt easyprivacy.txt assets/blocker.zip

Rules of our own are in tools/extra.txt.

The package holds a Manifest V3 extension without any script. Its rules are matched inside the web engine, so requests
never pass through Gennium. Two extra files are read by Gennium itself:
  sites.txt   element hiding rules for one site, `domain<TAB>selectors to hide<TAB>selectors to show again`
  popups.txt  hosts of pop-ups and scam pages, never opened from another site
  hosts.txt   all ad hosts, not opened from another site unless the user clicked

The lists are by The EasyList authors (https://easylist.to/), used under CC BY-SA 3.0. So is the package.
"""
import collections, hashlib, json, pathlib, re, sys, zipfile

TYPES = {"script": "script", "image": "image", "stylesheet": "stylesheet", "object": "object", "xmlhttprequest": "xmlhttprequest",
         "subdocument": "sub_frame", "ping": "ping", "websocket": "websocket", "font": "font", "media": "media", "other": "other"}
# Public key of the package. The engine derives the extension ID from it, so the ID never changes.
KEY = "R2Vubml1bSBhZCBibG9ja2Vy"
HOST = re.compile(r"[a-z0-9]([a-z0-9-]*[a-z0-9])?(\.[a-z0-9]([a-z0-9-]*[a-z0-9])?)+")

groups = collections.OrderedDict()  # condition -> request domains
rules, hosts, popups, no_generic = [], set(), set(), set()
generic, hide, show = [], collections.defaultdict(list), collections.defaultdict(list)
skipped = collections.Counter()


def domains(text, sep):
    """(included, excluded), or None when nothing usable is left of a list that named sites."""
    yes, no, named = [], [], False
    for d in text.lower().split(sep):
        neg, d = d.startswith("~"), d.lstrip("~").strip()
        named |= not neg and bool(d)
        if HOST.fullmatch(d):
            (no if neg else yes).append(d)
    return None if named and not yes else (sorted(set(yes)), sorted(set(no)))


def cosmetic(line):
    m = re.search(r"#(@|\?|\$|%|@\?|@\$)?#", line)
    if not m:
        return False
    kind, where, sel = m.group(1) or "", line[: m.start()], line[m.end():].strip()
    if kind not in ("", "@") or re.search(r":(-abp-|has-text|contains|matches-|upward|xpath|remove|style)", sel) or "{" in sel:
        skipped["cosmetic"] += 1
        return True
    if not where:
        generic.append(sel)
        return True
    d = domains(where, ",")
    if d is None or not d[0]:
        skipped["cosmetic site"] += 1
        return True
    for x in d[0]:
        (show if kind else hide)[x].append(sel)
    for x in d[1]:
        show[x].append(sel)
    return True


def network(line, ads):
    allow = line.startswith("@@")
    pat, opts = line[2:] if allow else line, ""
    m = re.search(r"\$(~?[a-z][a-z0-9-]*(=[^,]*)?(,~?[a-z][a-z0-9-]*(=[^,]*)?)*)$", pat)
    if m:
        pat, opts = pat[: m.start()], m.group(1)
    c, yes, no, popup, page, hiding, urgent = {}, set(), set(), False, False, False, False
    for o in filter(None, opts.split(",")):
        name, _, val = o.partition("=")
        neg, name = name.startswith("~"), name.lstrip("~")
        if name == "third-party":
            c["domainType"] = "firstParty" if neg else "thirdParty"
        elif name == "match-case":
            c["isUrlFilterCaseSensitive"] = True
        elif name == "domain":
            d = domains(val, "|")
            if d is None:
                skipped["domain"] += 1
                return
            if d[0]: c["initiatorDomains"] = d[0]
            if d[1]: c["excludedInitiatorDomains"] = d[1]
        elif name in TYPES:
            (no if neg else yes).add(TYPES[name])
        elif name in ("popup", "document", "doc"):
            popup |= not neg and (name == "popup" or not allow)
            page |= not neg and allow and name != "popup"
        elif name == "important" and not allow:
            urgent = True
        elif name in ("generichide", "elemhide") and allow:
            hiding = True
        else:
            skipped["$" + name] += 1
            return
    pure = re.fullmatch(r"\|\|([^/^*|:]+)\^?", pat)
    pure = pure and HOST.fullmatch(pure.group(1).lower()) and pure.group(1).lower()
    if hiding and pure:
        no_generic.add(pure)
    if ads and not allow and pure and (popup or not yes and not no and "initiatorDomains" not in c):
        hosts.add(pure)
        if popup:
            popups.add(pure)
    if (popup or hiding) and not yes and not no and not page:
        return
    if page:
        yes = {"main_frame", "sub_frame"}
    if yes:
        c["resourceTypes"] = sorted(yes)
    elif no:
        c["excludedResourceTypes"] = sorted(no | {"main_frame"})
    act = "allowAllRequests" if page else "allow" if allow else "block!" if urgent else "block"
    if pure:
        groups.setdefault((act, json.dumps(c, sort_keys=True)), set()).add(pure)
        return
    if len(pat) > 1 and pat[0] == "/" == pat[-1]:
        # The engine's regular expressions have no lookaround or back references.
        if re.search(r"\(\?[=!<]|\\[1-9]", pat):
            skipped["regex"] += 1
            return
        c["regexFilter"] = pat[1:-1]
    else:
        pat = pat.strip("*") if not pat.startswith("||*") else pat[3:]
        if not pat.isascii() or len(pat) < 2 and "initiatorDomains" not in c:
            skipped["pattern"] += 1
            return
        if pat:
            c["urlFilter"] = pat
    rules.append((act, c))


def main(easylist, easyprivacy, out):
    version = "1"
    for n, name in enumerate((easylist, easyprivacy, pathlib.Path(__file__).with_name("extra.txt"))):
        for line in open(name, encoding="utf-8"):
            line = line.strip()
            if not n and (m := re.match(r"! Version: (\d{4})(\d\d)(\d\d)", line)):
                version = ".".join(str(int(x)) for x in m.groups())
            if line and line[0] not in "![" and not cosmetic(line):
                network(line, ads=not n)
    # Ad scripts of a network that keeps changing its domain, see `is_ad_script` in src/store.rs.
    for r in (r"^https?://[^/]+/[0-9]{1,2}/[0-9a-f]{32}$", r"^https?://[^/]+/[0-9a-f]{32}/invoke\.js$"):
        rules.append(("block", {"regexFilter": r, "resourceTypes": ["script"], "domainType": "thirdParty"}))
    rank = {"block": 1, "allow": 2, "allowAllRequests": 3, "block!": 4}
    every = [(a, dict(json.loads(c), requestDomains=sorted(d))) for (a, c), d in groups.items()] + rules
    seen, done = set(), []
    for a, c in every:
        k = a + json.dumps(c, sort_keys=True)
        if k not in seen:
            seen.add(k)
            done.append({"id": len(done) + 1, "priority": rank[a], "action": {"type": a.rstrip("!")}, "condition": c})
    # One rule per selector: a selector the engine does not know must not take others down with it.
    css = "".join(s + "{display:none!important}\n" for s in dict.fromkeys(generic))
    manifest = {
        "manifest_version": 3, "name": "Gennium ad blocker", "version": version, "key": KEY,
        "description": "EasyList and EasyPrivacy, (c) The EasyList authors, https://easylist.to/, CC BY-SA 3.0",
        "permissions": ["declarativeNetRequest"], "host_permissions": ["<all_urls>"],
        "declarative_net_request": {"rule_resources": [{"id": "ads", "enabled": True, "path": "ads.json"}]},
        "content_scripts": [{"matches": ["http://*/*", "https://*/*"], "all_frames": True, "run_at": "document_start", "css": ["hide.css"],
                             "exclude_matches": [f"*://*.{d}/*" for d in sorted(no_generic)]}],
    }
    sites = "".join(f"{d}\t{'§'.join(dict.fromkeys(hide[d]))}\t{'§'.join(dict.fromkeys(show[d]))}\n" for d in sorted(hide.keys() | show.keys()))
    files = {
        "manifest.json": json.dumps(manifest, separators=(",", ":")), "ads.json": json.dumps(done, separators=(",", ":")), "hide.css": css,
        "sites.txt": sites, "hosts.txt": "".join(h + "\n" for h in sorted(hosts)),
        "popups.txt": "".join(h + "\n" for h in sorted(popups)),
        "LICENSE.txt": "Made from EasyList and EasyPrivacy, (c) The EasyList authors, https://easylist.to/\n"
                       "Converted to another format by tools/filters.py of Gennium.\n"
                       "Licensed under Creative Commons Attribution-ShareAlike 3.0: https://creativecommons.org/licenses/by-sa/3.0/\n",
    }
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for name, text in files.items():
            z.writestr(zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0)), text.encode(), zipfile.ZIP_DEFLATED, 9)
    out = pathlib.Path(out)
    out.with_suffix(".sha256").write_text(hashlib.sha256(out.read_bytes()).hexdigest() + "\n")
    print("version", version, "| rules", len(done), "| regex", sum("regexFilter" in r["condition"] for r in done), "| hosts", len(hosts), "| popups", len(popups),
          "| generic", len(generic), "| sites", len(hide), "| no generic", len(no_generic), "| skipped", dict(skipped))
    print({n: len(t.encode()) for n, t in files.items()})


main(*sys.argv[1:])
