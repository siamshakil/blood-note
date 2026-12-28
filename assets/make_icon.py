"""Generate a fountain pen nib cut into a crimson ink drop."""
from pathlib import Path
from PIL import Image, ImageDraw

root = Path(__file__).parent
img = Image.new("RGBA", (1024,1024))
d = ImageDraw.Draw(img)
d.rounded_rectangle((24,24,1000,1000),radius=225,fill="#240d1a",outline="#731e3a",width=22)
d.polygon([(512,108),(260,462),(764,462)],fill="#ff375b")
d.ellipse((204,330,820,920),fill="#ff375b")
d.polygon([(512,108),(512,914),(740,778),(803,590)],fill="#d31646")
d.polygon([(512,293),(683,654),(584,788),(440,788),(341,654)],fill="#fff1e5")
d.line((512,294,512,587),fill="#380e21",width=34)
d.ellipse((456,533,568,645),fill="#380e21")
img = img.resize((256,256),Image.Resampling.LANCZOS)
img.save(root / "icon.png")
img.save(root / "icon.ico",sizes=[(i,i) for i in (16,24,32,48,64,128,256)])
