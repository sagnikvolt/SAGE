"""Which paintings the public program leaves out and gets from GitHub when they are wanted.

    py installer/paintings.py COMMIT

writes src/paintings.txt (where each lies in that commit, its size and its SHA-256) and a small copy of each into
src/small, which the program shows until the real one is there. COMMIT has to be on GitHub and to stay there."""
import hashlib, io, os, re, subprocess, sys
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
os.chdir(ROOT)
# The best ten of the vote are in the program: see ORDER in src/gallery/shelf.rs
INSIDE = ["Greenhouse Nap", "Jellyfish Ballroom", "Bookshop Rain", "Sky Isles", "Lantern River",
          "Starwhale", "Catnap", "Library Loft", "Balcony Stars", "Potion Kitchen"]
PETALS = {3: "Matcha Valley", 5: "Olive Summer", 7: "Wisteria Rain", 10: "Wild Oats", 12: "Cafe Apricot", 13: "Canal Glass"}


def blob(path):
    return subprocess.run(["git", "show", f"{commit}:{path}"], check=True, capture_output=True).stdout


commit = subprocess.run(["git", "rev-parse", sys.argv[1]], check=True, capture_output=True, text=True).stdout.strip()
files = subprocess.run(["git", "ls-tree", "-r", "--name-only", commit, "src/more"], check=True, capture_output=True, text=True).stdout.split()
found = [(f"petal/{n}", name) for n, name in PETALS.items()]
for file in files:
    if file.endswith(".jpg"):
        head = blob(file[:-3] + "hlsl").decode()
        found.append((file[4:-4], re.search(r"^// name: *(.*?)\s*$", head, re.M)[1]))
assert set(INSIDE) <= {name for _, name in found} and len({name for _, name in found}) == len(found)
os.makedirs("src/small", exist_ok=True)
for old in os.listdir("src/small"):
    os.remove(f"src/small/{old}")
lines, total, small = [commit], 0, 0
for path, name in found:
    if name in INSIDE:
        continue
    data = blob(f"src/{path}.jpg")
    lines.append(f"{name} | {path} | {len(data)} | {hashlib.sha256(data).hexdigest()}")
    picture = Image.open(io.BytesIO(data)).convert("RGB")
    w, h = picture.width // 4, picture.height // 4
    little = picture.resize((w, h), Image.LANCZOS)
    # Its sides are multiples of four, as the graphics card wants them; what is added lies outside of what is drawn
    whole = Image.new("RGB", (-(-w // 4) * 4, -(-h // 4) * 4))
    whole.paste(little.crop((0, h - 1, w, h)).resize((w, 4)), (0, h - 1))
    whole.paste(little, (0, 0))
    if whole.width != w:
        whole = little.resize(whole.size, Image.LANCZOS)
    to = f"src/small/{path.replace('/', '-')}.jpg"
    whole.save(to, "JPEG", quality=70, subsampling=2, optimize=True, progressive=True)
    total, small = total + len(data), small + os.path.getsize(to)
open("src/paintings.txt", "w", newline="\n").write("\n".join(lines) + "\n")
print(f"{len(lines) - 1} paintings, {total / 1e6:.1f} MB, small copies {small / 1e6:.2f} MB")
