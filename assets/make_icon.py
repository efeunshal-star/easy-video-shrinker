import sys
from PIL import Image, ImageDraw
out = sys.argv[1]
S = 1024
img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
d = ImageDraw.Draw(img)
# gradient rounded square
grad = Image.new("RGBA", (S, S))
gd = ImageDraw.Draw(grad)
top, bot = (59, 130, 246), (29, 78, 216)
for y in range(S):
    t = y / (S - 1)
    gd.line([(0, y), (S, y)], fill=tuple(int(a + (b - a) * t) for a, b in zip(top, bot)) + (255,))
mask = Image.new("L", (S, S), 0)
ImageDraw.Draw(mask).rounded_rectangle([40, 40, S - 40, S - 40], radius=220, fill=255)
img.paste(grad, (0, 0), mask)
d = ImageDraw.Draw(img)
W = (255, 255, 255, 255)
# inner frame (photo/video)
d.rounded_rectangle([330, 330, 694, 694], radius=60, outline=W, width=46)
# play triangle inside frame
d.polygon([(458, 420), (458, 604), (614, 512)], fill=W)
# four arrows pointing inward from corners
def arrow(tip, dx, dy):
    tx, ty = tip
    tail = (tx + dx * 170, ty + dy * 170)
    d.line([tail, tip], fill=W, width=46)
    h = 95
    d.polygon([(tx, ty), (tx + dx * h, ty), (tx, ty + dy * h)], fill=W)
    d.ellipse([tail[0]-23, tail[1]-23, tail[0]+23, tail[1]+23], fill=W)
arrow((290, 290), -1, -1)
arrow((734, 290), 1, -1)
arrow((290, 734), -1, 1)
arrow((734, 734), 1, 1)
img.resize((256, 256), Image.LANCZOS).save(out + "/icon.png")
img.save(out + "/icon.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
