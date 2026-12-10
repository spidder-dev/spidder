"""Render a Markdown doc to a print-ready HTML file for Chrome's PDF engine."""
import re
import sys
from pathlib import Path

import markdown

src, out_html, title = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]
text = src.read_text()

# The title, the status line and the introduction (everything before the
# first section) become the cover page, so the document opens with a proper
# title page and the introduction is not repeated on page two.
lines = text.split("\n")
h1 = next(l[2:].strip() for l in lines if l.startswith("# "))
status_at = next(i for i, l in enumerate(lines) if l.startswith("**Status:**"))
status = lines[status_at]
first_section = next(i for i, l in enumerate(lines) if l.startswith("## "))
intro = "\n".join(lines[status_at + 1:first_section]).strip()
body = "\n".join(lines[first_section:])

html_body = markdown.markdown(
    body,
    extensions=["extra", "tables", "fenced_code", "codehilite", "toc", "sane_lists"],
    extension_configs={"codehilite": {"noclasses": True, "pygments_style": "friendly"}},
)

# Keep each numbered section on a fresh page: readers of a printout navigate by
# section, and mid-page section starts make that harder.
# Drop the <hr> separators: section headings already break pages, and a rule
# stranded before a page break renders as an otherwise empty page.
html_body = html_body.replace("<hr />", "").replace("<hr>", "")
html_body = re.sub(r'<h2 id=', '<h2 class="pagebreak" id=', html_body)
# The cover already ends with a page break, so the first section does not.
html_body = html_body.replace('<h2 class="pagebreak" id=', '<h2 id=', 1)

status_html = markdown.markdown(status)
intro_html = markdown.markdown(intro)

doc = f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>{title}</title>
<base href="{src.parent.resolve().as_uri()}/">
<style>
  @page {{ size: A4; margin: 19mm 17mm 21mm; }}
  @page {{ @bottom-center {{ content: counter(page); }} }}
  * {{ box-sizing: border-box; }}
  html {{ -webkit-print-color-adjust: exact; print-color-adjust: exact; }}
  body {{
    font: 10.1pt/1.58 "Charter","Georgia","DejaVu Serif",serif;
    color: #15181d; margin: 0; hyphens: auto;
  }}
  .cover {{ page-break-after: always; padding-top: 54mm; }}
  .cover h1 {{
    font-family: "Helvetica Neue",Helvetica,Arial,sans-serif;
    font-size: 27pt; line-height: 1.18; font-weight: 700;
    letter-spacing: -.5px; margin: 0 0 10mm; color: #0b0d10;
  }}
  .cover .rule {{ width: 46mm; height: 3px; background: #2f6fdb; margin: 0 0 9mm; }}
  .cover .meta {{ font-size: 9.6pt; color: #3d444e; }}
  .cover .meta p {{ margin: 0 0 2.5mm; }}
  .cover .meta code {{ background: #eef1f6; }}
  .cover .note p {{ margin: 0 0 2.6mm; }}
  .cover .note p:last-child {{ margin-bottom: 0; }}
  .cover .note {{
    margin-top: 13mm; padding: 5mm 6mm; border-left: 3px solid #cfd6e2;
    background: #f7f9fc; font-size: 9.3pt; color: #39404a;
  }}
  h2, h3 {{ font-family: "Helvetica Neue",Helvetica,Arial,sans-serif; color: #0b0d10; }}
  h2 {{
    font-size: 15.5pt; font-weight: 700; letter-spacing: -.25px;
    margin: 0 0 5mm; padding-bottom: 2.4mm; border-bottom: 2px solid #2f6fdb;
  }}
  h2.pagebreak {{ page-break-before: always; }}
  h3 {{ font-size: 11.3pt; font-weight: 600; margin: 7.5mm 0 2.6mm; }}
  h3 + p, h2 + p {{ margin-top: 0; }}
  p {{ margin: 0 0 3.3mm; orphans: 3; widows: 3; }}
  strong {{ color: #000; font-weight: 700; }}
  a {{ color: #1b4fa8; text-decoration: none; }}
  ul, ol {{ margin: 0 0 3.6mm; padding-left: 6.5mm; }}
  li {{ margin-bottom: 1.5mm; }}
  code {{
    font-family: "DejaVu Sans Mono",Menlo,Consolas,monospace;
    font-size: 8.5pt; background: #f1f3f7; padding: .7mm 1.3mm;
    border-radius: 2px; color: #1d2430;
  }}
  pre {{
    background: #f8f9fb; border: 1px solid #e2e6ee; border-left: 3px solid #2f6fdb;
    border-radius: 3px; padding: 3.6mm 4.2mm; margin: 0 0 4.2mm;
    overflow: hidden; page-break-inside: avoid;
  }}
  pre code {{
    background: none; padding: 0; font-size: 7.9pt; line-height: 1.46;
    white-space: pre-wrap; word-break: break-word;
  }}
  table {{
    width: 100%; border-collapse: collapse; margin: 0 0 4.6mm;
    font-size: 8.8pt; page-break-inside: avoid;
  }}
  th {{
    background: #eff3f9; text-align: left; font-weight: 700; color: #0b0d10;
    font-family: "Helvetica Neue",Helvetica,Arial,sans-serif;
    padding: 2.1mm 2.6mm; border-bottom: 1.5px solid #9fb2cd;
  }}
  td {{ padding: 2.1mm 2.6mm; border-bottom: .5px solid #dfe4ec; vertical-align: top; }}
  tr:nth-child(even) td {{ background: #fafbfd; }}
  blockquote {{
    margin: 0 0 4mm; padding: 2.8mm 0 2.8mm 5mm;
    border-left: 3px solid #b9c5d8; color: #343b45; font-style: italic;
  }}
  blockquote p:last-child {{ margin-bottom: 0; }}
  hr {{ border: 0; border-top: .5px solid #dfe4ec; margin: 6mm 0; }}
  h2, h3 {{ page-break-after: avoid; }}
</style></head>
<body>
  <div class="cover">
    <div class="rule"></div>
    <h1>{h1}</h1>
    <div class="meta">{status_html}</div>
    <div class="note">{intro_html}</div>
  </div>
  {html_body}
</body></html>"""

out_html.write_text(doc)
print(f"html written: {len(doc):,} bytes")
