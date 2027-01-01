"""The pages of Huedock:  python3 site/huedock.py <folder of its Store pictures> <out>
index.html and privacy.html, with the features of the Store text, the skins of the program and the pictures of the last build."""
import html, json, pathlib, re, subprocess, sys

root = pathlib.Path(__file__).resolve().parent.parent
shots, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
text = json.loads((root / "brands/Huedock/store/listing.en.json").read_text("utf8"))
skins = re.findall(r'skin\("(\w+)", "([^"]+)", \[0x(\w+), 0x(\w+), 0x(\w+), 0x(\w+)\]', (root / "crates/shapes/src/skin.rs").read_text("utf8"))
free = re.search(r"FREE[^=]*=[^\[]*\[([^\]]+)\]", (root / "crates/core/src/pro.rs").read_text("utf8"))[1].count('"') // 2
e, SUPPORT, SOURCE = html.escape, "https://fighttech.vn/support.html", "https://github.com/fighttechvn/huedock"
(out / "img").mkdir(parents=True, exist_ok=True)
names = [x.split()[0] for x in (root / "brands/Huedock/store/pictures.txt").read_text("utf8").splitlines() if x and x[0] != "#"]
pictures = []
for name, caption in zip(names, text["captions"]):
    subprocess.run(["cwebp", "-quiet", "-q", "82", "-resize", "1600", "0", shots / f"{name}.png", "-o", out / f"img/{name}.webp"], check=True)
    pictures.append(f'<figure><img src="img/{name}.webp" alt="{e(caption)}" width="1600" height="900" loading="lazy"><figcaption>{e(caption)}</figcaption></figure>')
(out / "icon.png").write_bytes((root / "brands/Huedock/Assets/icon.png").read_bytes())

CSS = """
:root{--a:#e45c00;--bg:#e6ecfa;--ink:#06152c;--card:#fff;--on:#fff;color-scheme:light}
@media(prefers-color-scheme:dark){:root{--a:#fe7404;--bg:#06152c;--ink:#e6ecfa;--card:#14233c;--on:#06152c;color-scheme:dark}}
*{box-sizing:border-box;margin:0}html{scroll-behavior:smooth}
body{font:17px/1.6 "Segoe UI Variable Text","Segoe UI",system-ui,sans-serif;background:var(--bg);color:var(--ink);transition:background-color .25s,color .25s}
a{color:inherit}main,header,footer{width:min(1120px,100% - 40px);margin-inline:auto}
header{display:flex;align-items:center;gap:12px;padding:20px 0;font-weight:600}header img{width:36px;height:36px}header nav{margin-left:auto;display:flex;gap:20px;font-weight:400}
h1{font-size:clamp(38px,6vw,68px);line-height:1.06;letter-spacing:-.025em;max-width:15ch;text-wrap:balance}
h2{font-size:clamp(26px,3.4vw,38px);line-height:1.15;letter-spacing:-.015em;margin-bottom:14px;text-wrap:balance}
section{padding:56px 0}.top{padding:48px 0 32px}.top p{font-size:20px;max-width:56ch;margin:20px 0 28px}
.go{display:inline-block;background:var(--a);color:var(--on);padding:13px 26px;border-radius:99px;text-decoration:none;font-weight:600}
:focus-visible{outline:3px solid var(--ink);outline-offset:3px}
.skins{display:flex;flex-wrap:wrap;gap:10px;margin:24px 0 8px}.skins button{width:44px;height:44px;border-radius:14px;border:0;padding:0;cursor:pointer;display:grid;place-items:center}
.skins button i{width:20px;height:20px;border-radius:99px}.skins button[aria-pressed=true]{outline:3px solid var(--ink);outline-offset:2px}
figure{margin:0}figure img{width:100%;height:auto;display:block;border-radius:20px}figcaption{padding:10px 4px 0}
.pics{display:grid;gap:28px;grid-template-columns:repeat(2,1fr)}.pics figure:first-child{grid-column:1/-1}
.list{columns:2;column-gap:48px;padding-left:20px}.list li{margin-bottom:8px;break-inside:avoid}
.plans{display:grid;gap:16px;grid-template-columns:repeat(4,1fr);margin-top:24px}.plans div{background:var(--card);border-radius:20px;padding:22px}.plans b{display:block;font-size:28px}
details{background:var(--card);border-radius:16px;padding:14px 20px;margin-bottom:10px}summary{cursor:pointer;font-weight:600}details p{margin-top:8px}
footer{padding:32px 0 48px;display:flex;flex-wrap:wrap;gap:8px 24px}.doc{max-width:72ch;padding:32px 0}.doc h2{margin-top:36px;font-size:24px}.doc p,.doc ul{margin-bottom:14px}
@media(max-width:760px){.pics{grid-template-columns:1fr}.list{columns:1}.plans{grid-template-columns:1fr 1fr}header nav{gap:14px}}
@media(prefers-reduced-motion:reduce){*{transition:none!important;scroll-behavior:auto!important}}
"""


def page(name, title, about, body, script=""):
    (out / name).write_text(f"""<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{e(title)}</title><meta name="description" content="{e(about)}"><link rel="icon" href="icon.png"><style>{CSS}</style></head><body>
<header><img src="icon.png" alt=""><a href="./" style="text-decoration:none">Huedock</a><nav><a href="./#pro">Free and Pro</a><a href="{SUPPORT}">Support</a></nav></header>
<main>{body}</main>
<footer><a href="privacy.html">Privacy</a><a href="{SUPPORT}">Support and refunds</a><a href="{SOURCE}">Source code (GPL 3.0)</a><span>Not connected with Microsoft or the authors of Smooth.</span></footer>
{script}</body></html>""", "utf8")


swatches = "".join(f'<button type="button" aria-pressed="false" aria-label="{e(n)}" title="{e(n)}" data-c="{a},{d},{l},{k}" style="background:#{l}"><i style="background:#{a}"></i></button>' for _, n, a, d, l, k in skins)
qa = re.findall(r"^(.+\?)\n(.+)$", text["description"].split("QUESTIONS AND ANSWERS")[1].split("■")[0], re.M)
page("index.html", text["title"], text["shortDescription"][:155].rsplit(" ", 1)[0], f"""
<section class="top"><h1>Your taskbar, in a colour you like.</h1><p>Huedock is a rounded dock for Windows 11, with a Start menu, search, clipboard history and quick settings that all share one skin. Quit it and the Windows taskbar is back at once.</p>
<a class="go" href="#pro">See what is free</a><div class="skins" role="group" aria-label="Try a skin on this page">{swatches}</div><p style="margin:0;font-size:16px">Press a colour to try a skin on this page.</p></section>
<section><div class="pics">{''.join(pictures)}</div></section>
<section><h2>What is inside</h2><ul class="list">{''.join(f'<li>{e(x)}</li>' for x in text['features'])}</ul></section>
<section id="pro"><h2>The dock is free. Pro is for more colours.</h2><p>Everything Huedock does is free, without a time limit, and so are {free} skins. Pro opens the other {len(skins) - free}, a skin in your own two colours and another skin every day.</p>
<div class="plans"><div>Free<b>$0</b>{free} skins, every feature</div><div>Monthly<b>$5.99</b>Renews until you cancel</div><div>Yearly<b>$17.99</b>Renews until you cancel</div><div>Once<b>$29.99</b>Paid once and kept</div></div>
<p style="margin-top:20px">Prices in US dollars; tax may be added. You buy in Settings &gt; Pro: the page of Polar, our merchant of record, opens in your browser, and the licence key comes by e-mail. One key works on up to 3 PCs. You can have your money back within 7 days: write to <a href="{SUPPORT}">support</a>.</p></section>
<section><h2>Questions</h2>{''.join(f'<details><summary>{e(q)}</summary><p>{e(a)}</p></details>' for q, a in qa)}</section>""", """<script>
const dark = matchMedia('(prefers-color-scheme: dark)'), root = document.documentElement.style, all = document.querySelectorAll('.skins button');
let now = null;
// Dark writing on a light button, white on a dark one.
const on = c => { const [r, g, b] = [0, 2, 4].map(i => (parseInt(c.slice(i, i + 2), 16) / 255) ** 2.2); return .2126 * r + .7152 * g + .0722 * b > .3 ? '#111' : '#fff'; };
function wear() {
  if (!now) return;
  const [a, d, l, k] = now.split(','), button = dark.matches ? d : a;
  for (const [n, v] of Object.entries({ '--a': '#' + button, '--on': on(button), '--bg': '#' + (dark.matches ? k : l), '--ink': '#' + (dark.matches ? l : k), '--card': dark.matches ? `color-mix(in srgb, #${k} 88%, white)` : '#fff' })) root.setProperty(n, v);
}
all.forEach(b => b.onclick = () => { now = b.dataset.c; all.forEach(x => x.ariaPressed = x === b); wear(); });
dark.onchange = wear;
</script>""")

privacy = (root / "docs/STORE.md").read_text("utf8").split("## Privacy text")[1].split("\n## ")[0]
paragraphs = re.sub(r"^> ?", "", "\n".join(x for x in privacy.splitlines() if x.startswith(">")), flags=re.M).replace("<Name>", "Huedock").split("\n\n")
page("privacy.html", "Privacy: Huedock", "What Huedock stores, what it sends, and how to switch it off.", '<div class="doc"><h1>Privacy</h1><p>1 January 2027</p>'
     + "".join(f"<p>{re.sub(r'[*]([^*]+)[*]', r'<b>\1</b>', re.sub(r'`([^`]+)`', r'<code>\1</code>', e(' '.join(p.split()))))}</p>" for p in paragraphs)
     + f'<h2>Who handles the data</h2><p>The server at fighttech.vn is run by FightTech. Cloudflare protects the way to it, and Polar takes payments. To see or delete what belongs to a purchase, write to <a href="{SUPPORT}">support</a>.</p></div>')
print(f"{len(skins)} skins, {free} free, {len(pictures)} pictures, {len(qa)} questions")
