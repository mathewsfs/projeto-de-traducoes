"""Star Wars: Knights of the Old Republic (KOTOR 1): troca os textos do dialog.tlk."""
import hashlib
import os
import struct

import tlk
from instalador import ROOT, nucleo

TRANSLATION = os.path.join(ROOT, 'kotor1-ptbr', 'traducao', 'ptbr.tsv')
# SHA-256 dos textos em inglês em sequência: reconhece cópias de outras lojas com o mesmo texto e bytes diferentes
TEXT_SHA = '4505f015a639187b506ad83928ff78927db3a569aa571b6e8e78474802696659'


def text_sha(data):
    digest = hashlib.sha256()
    for row in tlk.read(data)[1]:
        text = row['text'].encode('cp1252')
        digest.update(struct.pack('<I', len(text)) + text)
    return digest.hexdigest()


def accepts(name, data, expected=TEXT_SHA):
    try:
        return struct.unpack_from('<I', data, 8)[0] == 0 and text_sha(data) == expected
    except Exception:  # arquivo ilegível não é original
        return False


def build(originals, translation=TRANSLATION):
    lang, rows = tlk.read(originals['dialog.tlk'])
    done = 0
    with open(translation, encoding='utf-8') as fh:
        for line in fh:
            line = line.rstrip('\n')
            if '\t' not in line:
                continue
            gid, pt = line.split('\t', 1)
            row = rows[int(gid)]
            # as pontas em branco são calculadas no texto com \n escapado (como os lotes): a tradução já traz os \n das pontas
            en = row['text'].replace('\n', '\\n')
            lead = en[:len(en) - len(en.lstrip())]
            trail = en[len(en.rstrip()):]
            new = (lead + pt.strip() + trail).replace('\\n', '\n')
            assert new.count('\n') == row['text'].count('\n'), f'quebras de linha diferentes no id {gid}'
            row['text'] = new
            done += 1
    return {'dialog.tlk': tlk.build(lang, rows)}, f'Tradução instalada: {done} textos em português (dialog.tlk).'


GAME = nucleo.Game(
    key='kotor1-ptbr',
    title='Star Wars: Knights of the Old Republic',
    files=(nucleo.GameFile('dialog.tlk', 'dialog.tlk',
                           '85092f38c3d70592c3d58e6494c1d08b8c3bde436df08a06f927e6bcea094212'),),  # Amazon/Heroic
    process='swkotor.exe',
    build=build,
    repair='Use a opção de verificar ou reparar os arquivos do jogo na loja (Steam, GOG, Heroic) e tente de novo.',
    steam_dir='swkotor',
    other_dirs=('~/Games/Heroic/Star Wars Knights of the Old Republic',
                r'C:\GOG Games\Star Wars - KotOR',
                r'C:\Program Files (x86)\GOG Galaxy\Games\Star Wars - KotOR'),
    markers=('swkotor.exe',),
    accepts=accepts,
)
