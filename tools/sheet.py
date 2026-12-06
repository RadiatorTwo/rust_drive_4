# Contact sheet of screenshots: python tools/sheet.py <folder> <out.png> [count]
import sys, glob, os
from PIL import Image, ImageDraw
files = sorted(glob.glob(sys.argv[1] + '/*.png'))
files = [f for f in files if 'sheet' not in f and 'view' not in f]
n = int(sys.argv[3]) if len(sys.argv) > 3 else 20
step = max(1, len(files) // n)
files = files[::step][:n]
cols = 4; w, h = 320, 240
rows = (len(files) + cols - 1) // cols
sheet = Image.new('RGB', (cols * w, rows * (h + 14)), 'white')
d = ImageDraw.Draw(sheet)
for k, f in enumerate(files):
    im = Image.open(f).convert('RGB').resize((w, h))
    x, y = k % cols * w, k // cols * (h + 14)
    sheet.paste(im, (x, y + 14))
    d.text((x + 2, y), os.path.basename(f), fill='black')
sheet.save(sys.argv[2])
