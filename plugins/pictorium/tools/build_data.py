"""Writes data/<set>.gz from the Iconify sets: one line an icon, `name<TAB>[width height<TAB>]body`.
Run it from the plugin's folder to take newer versions."""
import gzip, json, urllib.request

for name in ["lucide", "tabler", "ph", "heroicons", "material-symbols", "radix-icons"]:
    with urllib.request.urlopen(f"https://cdn.jsdelivr.net/npm/@iconify-json/{name}/icons.json") as r:
        data = json.load(r)
    wide, high = data.get("width", 16), data.get("height", 16)
    lines = []
    for icon, v in sorted(data["icons"].items()):
        if v.get("hidden"):
            continue
        body = v["body"].replace("\n", " ").replace("\t", " ")
        w, h = v.get("width", wide), v.get("height", high)
        size = "" if (w, h) == (wide, high) else f"{w} {h}\t"
        lines.append(f"{icon}\t{size}{body}")
    with open(f"data/{name}.gz", "wb") as out:
        out.write(gzip.compress("\n".join(lines).encode(), 9, mtime=0))
    print(name, len(lines), wide, high)
