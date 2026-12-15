"""Autoteste do validar.py: python3 -I -B ferramentas/teste_validar.py"""
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.realpath(__file__)))
import validar  # noqa: E402


def run(en, pt):
    with tempfile.TemporaryDirectory() as d:
        src, out = os.path.join(d, 'src.tsv'), os.path.join(d, 'out.tsv')
        open(src, 'w', encoding='utf-8').write(f'u00000\t{en}\n')
        open(out, 'w', encoding='utf-8').write(f'u00000\t{pt}\n')
        return validar.check('x', src, [out])[0]


ok = 'Sou <FullName>. Vim com a Bastila.\\nAdeus [Sucesso]'
en = "I'm <FullName>. I came with Bastila.\\nBye [Success]"
assert run(en, ok) == [], 'tradução correta deveria passar'
assert run(en, ok.replace('<FullName>', 'Fulano')), 'código <FullName> sumiu e não foi pego'
assert run(en, ok.replace('\\n', ' ')), 'quebra de linha sumiu e não foi pega'
assert run(en, ok.replace('[Sucesso]', 'Sucesso]')), 'colchete faltando não foi pego'
assert run(en, ok + ' ✓'), 'caractere fora da fonte não foi pego'
assert run('Hello <sir/madam>.', 'Olá <senhor/senhora>.'), 'token de gênero traduzido não foi pego'
assert run('Hello <sir/madam>.', 'Olá.') == [], 'frase neutra deveria passar'
print('ok: validar.py pega código, quebra de linha, colchete e caractere fora da fonte')
