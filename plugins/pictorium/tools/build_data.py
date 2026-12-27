"""Writes data/<set>.gz from the Iconify sets: one line an icon, `name<TAB>[width height<TAB>]body`.
Run it from the plugin's folder. To take a newer version, change it and its SHA-256 below (the error gives it).
What is written in the users' code comes from here: each file is pinned, and each drawing checked."""
import gzip, hashlib, json, re, urllib.request
import xml.etree.ElementTree as ET

SETS = {
    "lucide": ("1.2.169", "87fb53bb9d17c301c04a8fdd7f6b6f67acda2150920820d1dcbda7731378d779"),
    "tabler": ("1.2.54", "d1b94bb50e2d84e26a61971c19e1921ffb66a1bf2050817745dfb7e25456c5f5"),
    "ph": ("1.2.2", "cf75b3541b06b3bb40f9e40880d4fb34a648c02c4bc8181f49b7db40e0f53d3c"),
    "heroicons": ("1.2.3", "a132691d3f539ab797fc009a3467d86f558429612657f1f0cad31b4fdad63cd7"),
    "material-symbols": ("1.2.103", "dd92d389275445c65028cd2577368133cbcba2e248144b90ce1a5c2f866e1e9c"),
    "radix-icons": ("1.2.6", "7590463216db2907313b6ca239e5e1975c36c5bd2735d044dc8be264ff1ff751"),
}
# Shapes and paint only: no script, no link out, nothing that runs.
TAGS = {"g", "path", "circle", "ellipse", "rect", "line", "polyline", "polygon", "defs", "mask", "clipPath", "symbol", "use", "linearGradient", "radialGradient", "stop"}


# No `style` and no `on…`.
ATTRIBUTES = {"clip-rule", "cx", "cy", "d", "fill", "fill-rule", "height", "href", "id", "mask", "opacity", "r", "rx", "ry", "stroke", "stroke-linecap", "stroke-linejoin", "stroke-width", "transform", "width", "x", "y"}


def check(name, body):
    assert re.fullmatch(r"[a-z0-9]+(-[a-z0-9]+)*", name), f"name: {name}"
    assert "{" not in body and "}" not in body and "<!" not in body and "<?" not in body, name
    for node in ET.fromstring(f"<svg xmlns:xlink='x'>{body}</svg>").iter():
        assert node.tag == "svg" or node.tag in TAGS, f"{name}: <{node.tag}>"
        for key, value in node.attrib.items():
            key = key.split("}")[-1]
            assert key in ATTRIBUTES, f"{name}: attribute {key}"
            assert "\\" not in value and "javascript:" not in value.lower(), f"{name}: {key}"
            assert key != "href" or re.fullmatch(r"#[\w-]+", value), f"{name}: {value}"
            assert "url(" not in value.lower() or re.fullmatch(r"url\(#[\w-]+\)", value), f"{name}: {value}"


for name, (version, digest) in SETS.items():
    with urllib.request.urlopen(f"https://cdn.jsdelivr.net/npm/@iconify-json/{name}@{version}/icons.json") as r:
        raw = r.read()
    got = hashlib.sha256(raw).hexdigest()
    assert got == digest, f"{name}@{version}: SHA-256 {got}"
    data = json.loads(raw)
    wide, high = data.get("width", 16), data.get("height", 16)
    lines = []
    for icon, v in sorted(data["icons"].items()):
        if v.get("hidden"):
            continue
        body = v["body"].replace("\n", " ").replace("\t", " ")
        w, h = v.get("width", wide), v.get("height", high)
        check(icon, body)
        assert all(type(n) is int and 0 < n <= 65535 for n in (w, h)), f"{icon}: size {w!r} {h!r}"
        size = "" if (w, h) == (wide, high) else f"{w} {h}\t"
        lines.append(f"{icon}\t{size}{body}")
    with open(f"data/{name}.gz", "wb") as out:
        out.write(gzip.compress("\n".join(lines).encode(), 9, mtime=0))
    print(name, len(lines), wide, high)
