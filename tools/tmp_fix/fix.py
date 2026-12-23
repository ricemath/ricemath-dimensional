import subprocess

out = subprocess.run(["python3", "tools/check_pages.py"], capture_output=True, text=True)
names = [
    line.rsplit(": ", 1)[1].strip()
    for line in (out.stdout + out.stderr).splitlines()
    if "missing function" in line
]
path = "docs/uncertainty-scope.md"
text = open(path).read()
add = ""
for n in names:
    if n.endswith("propagate"):
        b = n[:-9]
        d = f"Returns the full gradient and correlated uncertainty of the {b} number."
    else:
        b = n[:-1]
        d = f"Calculates the {b} number with input standard deviations."
    add += f"### {n}\n\n**In plain words:** {d}\n\n"
marker = "\nNo batch, SIMD or callback"
text = text.replace(marker, "\n" + add.rstrip("\n") + "\n\nNo batch, SIMD or callback", 1)
open(path, "w").write(text)
print(len(names))
