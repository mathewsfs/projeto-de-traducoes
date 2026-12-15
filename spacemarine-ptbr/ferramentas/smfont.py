"""Ferramentas do spike: ler/escrever DefineFont3 + FontTextureInfo (Scaleform) e shapes SWF."""
import struct


# ---------------- bits ----------------
class BitReader:
    def __init__(self, data, pos=0):
        self.data, self.byte, self.bit = data, pos, 0

    def ub(self, n):
        v = 0
        for _ in range(n):
            b = (self.data[self.byte] >> (7 - self.bit)) & 1
            v = (v << 1) | b
            self.bit += 1
            if self.bit == 8:
                self.bit, self.byte = 0, self.byte + 1
        return v

    def sb(self, n):
        if n == 0:
            return 0
        v = self.ub(n)
        if v & (1 << (n - 1)):
            v -= 1 << n
        return v

    def align(self):
        if self.bit:
            self.bit, self.byte = 0, self.byte + 1


class BitWriter:
    def __init__(self):
        self.bits = []

    def ub(self, n, v):
        assert 0 <= v < (1 << n) or n == 0, (n, v)
        for i in range(n - 1, -1, -1):
            self.bits.append((v >> i) & 1)

    def sb(self, n, v):
        assert -(1 << (n - 1)) <= v < (1 << (n - 1)), (n, v)
        self.ub(n, v & ((1 << n) - 1))

    def getvalue(self):
        bits = self.bits + [0] * (-len(self.bits) % 8)
        out = bytearray()
        for i in range(0, len(bits), 8):
            b = 0
            for x in bits[i:i + 8]:
                b = (b << 1) | x
            out.append(b)
        return bytes(out)


def sbits(*vals):
    n = 1
    for v in vals:
        while not (-(1 << (n - 1)) <= v < (1 << (n - 1))):
            n += 1
    return n


# ---------------- shapes (glifos) ----------------
def parse_glyph(data):
    """Devolve lista de contornos: [ (x0,y0), [('L',x,y) | ('Q',cx,cy,x,y), ...] ] em coordenadas absolutas."""
    r = BitReader(data)
    nfill, nline = r.ub(4), r.ub(4)
    x = y = 0
    contours = []
    cur = None
    while True:
        if r.ub(1) == 0:
            flags = r.ub(5)
            if flags == 0:
                break
            new_styles, line_style, fill1, fill0, move_to = [(flags >> i) & 1 for i in (4, 3, 2, 1, 0)]
            if move_to:
                nb = r.ub(5)
                x, y = r.sb(nb), r.sb(nb)
                cur = [(x, y), []]
                contours.append(cur)
            if fill0:
                r.ub(nfill)
            if fill1:
                r.ub(nfill)
            if line_style:
                r.ub(nline)
            if new_styles:
                raise ValueError('new styles em glifo')
        else:
            if cur is None:
                cur = [(x, y), []]
                contours.append(cur)
            if r.ub(1):  # straight
                nb = r.ub(4) + 2
                if r.ub(1):
                    dx, dy = r.sb(nb), r.sb(nb)
                elif r.ub(1):
                    dx, dy = 0, r.sb(nb)
                else:
                    dx, dy = r.sb(nb), 0
                x, y = x + dx, y + dy
                cur[1].append(('L', x, y))
            else:
                nb = r.ub(4) + 2
                cdx, cdy, adx, ady = r.sb(nb), r.sb(nb), r.sb(nb), r.sb(nb)
                cx, cy = x + cdx, y + cdy
                x, y = cx + adx, cy + ady
                cur[1].append(('Q', cx, cy, x, y))
    return contours


def write_glyph(contours):
    w = BitWriter()
    w.ub(4, 1)  # NumFillBits
    w.ub(4, 0)  # NumLineBits
    first = True
    for (sx, sy), edges in contours:
        flags = 0b00001  # move_to
        if first:
            flags |= 0b00010  # fill style 0 (como os glifos originais)
        w.ub(1, 0)
        w.ub(5, flags)
        nb = sbits(sx, sy)
        w.ub(5, nb)
        w.sb(nb, sx)
        w.sb(nb, sy)
        if first:
            w.ub(1, 1)
            first = False
        x, y = sx, sy
        for e in edges:
            if e[0] == 'L':
                dx, dy = e[1] - x, e[2] - y
                w.ub(1, 1)
                w.ub(1, 1)
                nb = max(2, sbits(dx, dy))
                w.ub(4, nb - 2)
                if dx and dy:
                    w.ub(1, 1)
                    w.sb(nb, dx)
                    w.sb(nb, dy)
                elif dx == 0:
                    w.ub(1, 0)
                    w.ub(1, 1)
                    w.sb(nb, dy)
                else:
                    w.ub(1, 0)
                    w.ub(1, 0)
                    w.sb(nb, dx)
                x, y = e[1], e[2]
            else:
                cdx, cdy = e[1] - x, e[2] - y
                adx, ady = e[3] - e[1], e[4] - e[2]
                w.ub(1, 1)
                w.ub(1, 0)
                nb = max(2, sbits(cdx, cdy, adx, ady))
                w.ub(4, nb - 2)
                for v in (cdx, cdy, adx, ady):
                    w.sb(nb, v)
                x, y = e[3], e[4]
    w.ub(1, 0)
    w.ub(5, 0)
    return w.getvalue()


def bbox(contours):
    xs, ys = [], []
    for (sx, sy), edges in contours:
        xs.append(sx)
        ys.append(sy)
        for e in edges:
            xs += e[1::2]
            ys += e[2::2]
    return min(xs), min(ys), max(xs), max(ys)


def shift(contours, dx, dy):
    out = []
    for (sx, sy), edges in contours:
        ne = []
        for e in edges:
            if e[0] == 'L':
                ne.append(('L', e[1] + dx, e[2] + dy))
            else:
                ne.append(('Q', e[1] + dx, e[2] + dy, e[3] + dx, e[4] + dy))
        out.append([(sx + dx, sy + dy), ne])
    return out


# ---------------- DefineFont3 ----------------
class Font3:
    def __init__(self, t):
        self.fid, self.flags, self.lang = struct.unpack('<HBB', t[:4])
        nlen = t[4]
        self.name = t[5:5 + nlen]
        q = 5 + nlen
        n = struct.unpack('<H', t[q:q + 2])[0]
        q += 2
        self.wide_offsets = bool(self.flags & 0x08)
        osz = 4 if self.wide_offsets else 2
        fmt = '<I' if self.wide_offsets else '<H'
        base = q
        offs = [struct.unpack(fmt, t[q + i * osz:q + (i + 1) * osz])[0] for i in range(n)]
        cto = struct.unpack(fmt, t[q + n * osz:q + (n + 1) * osz])[0]
        bounds = offs + [cto]
        self.shapes = [t[base + bounds[i]:base + bounds[i + 1]] for i in range(n)]
        self.codes = [struct.unpack('<H', t[base + cto + 2 * i:base + cto + 2 * i + 2])[0] for i in range(n)]
        self.rest = t[base + cto + 2 * n:]  # layout (ascent/descent/leading/advances/bounds/kerning)
        self.has_layout = bool(self.flags & 0x80)
        if self.has_layout:
            self.ascent, self.descent, self.leading = struct.unpack('<hhh', self.rest[:6])
            self.advances = list(struct.unpack('<%dh' % n, self.rest[6:6 + 2 * n]))
            self.after_adv = self.rest[6 + 2 * n:]

    def layout_parts(self):
        """Separa after_adv em bounds (lista de RECTs) e kerning (bytes crus)."""
        n = len(self.shapes)
        r = BitReader(self.after_adv)
        rects = []
        for _ in range(n):
            nb = r.ub(5)
            rects.append([r.sb(nb) for _ in range(4)])  # xmin, xmax, ymin, ymax
            r.align()
        return rects, self.after_adv[r.byte:]

    def set_layout_parts(self, rects, kerning):
        out = b''
        for xmin, xmax, ymin, ymax in rects:
            w = BitWriter()
            nb = sbits(xmin, xmax, ymin, ymax)
            w.ub(5, nb)
            for v in (xmin, xmax, ymin, ymax):
                w.sb(nb, v)
            out += w.getvalue()
        self.after_adv = out + kerning

    def index(self, ch):
        return self.codes.index(ord(ch))

    def build(self):
        n = len(self.shapes)
        wide = self.wide_offsets
        osz = 4 if wide else 2
        table = (n + 1) * osz
        offs, pos = [], table
        for s in self.shapes:
            offs.append(pos)
            pos += len(s)
        cto = pos
        if not wide and cto > 0xFFFF:
            raise ValueError('precisa de WideOffsets')
        fmt = '<I' if wide else '<H'
        out = struct.pack('<HBB', self.fid, self.flags, self.lang) + bytes([len(self.name)]) + self.name
        out += struct.pack('<H', n)
        out += b''.join(struct.pack(fmt, o) for o in offs) + struct.pack(fmt, cto)
        out += b''.join(self.shapes)
        out += b''.join(struct.pack('<H', c) for c in self.codes)
        if self.has_layout:
            out += struct.pack('<hhh', self.ascent, self.descent, self.leading)
            out += struct.pack('<%dh' % n, *self.advances)
            out += self.after_adv
        else:
            out += self.rest
        return out


# ---------------- FontTextureInfo (1002) ----------------
class TexInfo:
    def __init__(self, t):
        self.tex_id, self.fmt = struct.unpack('<IH', t[:6])
        nlen = t[6]
        self.fname = t[7:7 + nlen]
        q = 7 + nlen
        self.w, self.h, self.pad, self.nominal, ng = struct.unpack('<HHBHH', t[q:q + 9])
        q += 9
        self.glyphs = []
        for i in range(ng):
            self.glyphs.append(list(struct.unpack('<6f', t[q:q + 24])))
            q += 24
        nf = struct.unpack('<H', t[q:q + 2])[0]
        q += 2
        self.fonts = []
        for i in range(nf):
            fid, n = struct.unpack('<HH', t[q:q + 4])
            q += 4
            m = []
            for j in range(n):
                m.append(list(struct.unpack('<HH', t[q:q + 4])))
                q += 4
            self.fonts.append([fid, m])
        self.tail = t[q:]

    def build(self):
        out = struct.pack('<IH', self.tex_id, self.fmt) + bytes([len(self.fname)]) + self.fname
        out += struct.pack('<HHBHH', self.w, self.h, self.pad, self.nominal, len(self.glyphs))
        out += b''.join(struct.pack('<6f', *g) for g in self.glyphs)
        out += struct.pack('<H', len(self.fonts))
        for fid, m in self.fonts:
            out += struct.pack('<HH', fid, len(m))
            out += b''.join(struct.pack('<HH', a, b) for a, b in m)
        return out + self.tail


# ---------------- SWF/GFX ----------------
def split_tags(swf):
    nbits = swf[8] >> 3
    p = 8 + (5 + 4 * nbits + 7) // 8 + 4
    head = swf[:p]
    tags = []
    while p + 2 <= len(swf):
        cl = struct.unpack('<H', swf[p:p + 2])[0]
        p += 2
        code, ln = cl >> 6, cl & 0x3f
        long_form = ln == 0x3f
        if long_form:
            ln = struct.unpack('<I', swf[p:p + 4])[0]
            p += 4
        tags.append([code, swf[p:p + ln], long_form])
        p += ln
        if code == 0:
            break
    return head, tags


def join_tags(head, tags):
    body = b''
    for code, data, long_form in tags:
        if long_form or len(data) >= 0x3f:
            body += struct.pack('<HI', (code << 6) | 0x3f, len(data)) + data
        else:
            body += struct.pack('<H', (code << 6) | len(data)) + data
    swf = bytearray(head + body)
    swf[4:8] = struct.pack('<I', len(swf))
    return bytes(swf)
