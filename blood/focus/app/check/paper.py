import sys


def paper(count, word):
    bodies = {1: "<< /Type /Catalog /Pages 2 0 R /Outlines 5 0 R >>", 3: "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>", 4: "<< /Type /Font /Subtype /Type1 /BaseFont /Times-Bold /Encoding /WinAnsiEncoding >>"}
    first = 6
    last = first + 2 * (count - 1)
    kids = " ".join("%d 0 R" % (first + 2 * i) for i in range(count))
    bodies[2] = "<< /Type /Pages /Kids [%s] /Count %d /MediaBox [0 0 420 595] /Resources << /Font << /F 3 0 R /G 4 0 R >> >> >>" % (kids, count)
    for i in range(count):
        lines = ["0.85 0.9 1 rg 40 500 340 50 re f 0 g", "BT /G 22 Tf 50 517 Td (%s %d) Tj ET" % (word, i + 1), "BT /F 11 Tf 14 TL 50 470 Td"]
        for j in range(24):
            lines.append("(Line %d of page %d, with some words to read and to find.) '" % (j + 1, i + 1))
        lines.append("(Needle in page %d) ' ET" % (i + 1) if i % 3 == 0 else "ET")
        lines.append("BT 0 0 0.8 rg /F 11 Tf 50 80 Td (Go to the end) Tj 150 0 Td (Read more) Tj ET")
        text = "\n".join(lines)
        links = "[<< /Subtype /Link /Rect [50 75 130 95] /Dest [%d 0 R /Fit] >> << /Subtype /Link /Rect [200 75 270 95] /A << /S /URI /URI (https://example.org/more) >> >>]" % last
        bodies[first + 2 * i] = "<< /Type /Page /Parent 2 0 R /Contents %d 0 R /Annots %s >>" % (first + 2 * i + 1, links)
        bodies[first + 2 * i + 1] = "<< /Length %d >>\nstream\n%s\nendstream" % (len(text), text)
    chapters = list(range(0, count, 4))
    start = last + 2
    bodies[5] = "<< /First %d 0 R /Last %d 0 R /Count %d >>" % (start, start + len(chapters) - 1, len(chapters))
    for at, page in enumerate(chapters):
        beside = ("/Prev %d 0 R " % (start + at - 1) if at else "") + ("/Next %d 0 R " % (start + at + 1) if at + 1 < len(chapters) else "")
        bodies[start + at] = "<< /Title (Chapter %d) /Parent 5 0 R %s/Dest [%d 0 R /XYZ 0 595 0] >>" % (at + 1, beside, first + 2 * page)
    out, places = "%PDF-1.7\n", {}
    for number in sorted(bodies):
        places[number] = len(out)
        out += "%d 0 obj\n%s\nendobj\n" % (number, bodies[number])
    table = len(out)
    out += "xref\n0 %d\n0000000000 65535 f \n" % (len(bodies) + 1) + "".join("%010d 00000 n \n" % places[number] for number in sorted(places))
    return out + "trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(bodies) + 1, table)


open(sys.argv[1], "w", encoding="latin-1", newline="").write(paper(int(sys.argv[2]), sys.argv[3]))
