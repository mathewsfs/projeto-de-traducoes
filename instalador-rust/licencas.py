"""Junta as licenças do que vai dentro do programa (dependências do Cargo.lock nos dois sistemas, a Noto Sans
e o que uma dependência embute com aviso próprio: fonte e protocolos do Wayland) em LICENCAS-DE-TERCEIROS.txt, que acompanha o pacote. Rodar depois de mudar dependência: python3 licencas.py"""
import json
import os
import re
import subprocess

HERE = os.path.dirname(os.path.realpath(__file__))
TARGETS = ('x86_64-unknown-linux-gnu', 'x86_64-pc-windows-msvc')
PREFIXES = ('LICENSE', 'LICENCE', 'COPYING', 'NOTICE', 'UNLICENSE')


def cargo(*args):
    return subprocess.run([os.environ.get('CARGO', 'cargo'), *args, '--offline', '--locked'], cwd=HERE,
                          capture_output=True, text=True, encoding='utf-8', check=True).stdout


def used():
    """Nome e versão de tudo o que é compilado para dentro do programa."""
    found = set()
    for target in TARGETS:
        for line in cargo('tree', '-e', 'normal', '--prefix', 'none', '--target', target).splitlines():
            parts = line.split()
            if parts and parts[0] != 'traducoes-ptbr':
                found.add((parts[0], parts[1][1:]))
    return sorted(found)


def license_files(package):
    folder = os.path.dirname(package['manifest_path'])
    texts = []
    for name in sorted(os.listdir(folder)):
        path = os.path.join(folder, name)
        if name.upper().startswith(PREFIXES) and os.path.isfile(path):
            with open(path, encoding='utf-8', errors='replace') as fh:
                texts.append(fh.read().replace('\r\n', '\n').strip())
    return texts


# fonte que o sctk-adwaita embute para o título da janela no Wayland; o crate não traz o aviso dela
CANTARELL = """Cantarell (Cantarell-Regular.ttf, embutida pelo sctk-adwaita, sem alteração)
Copyright (c) 2009-2011, Understanding Limited (dave@understandinglimited.com),
Copyright (c) 2010-2011, Jakub Steiner (jimmac@gmail.com).
Licença: SIL Open Font License, Version 1.1 (o texto está acima, junto da Noto Sans)."""


# os protocolos do KDE são LGPL, e o de desfoque (blur) vai no binário de Linux
LGPL = """Os protocolos marcados LGPL-2.1-or-later são usados sob a licença abaixo. O código-fonte completo deste programa
e o jeito de montá-lo estão em https://github.com/mathewsfs/projeto-de-traducoes: dá para trocar essas partes e montar de novo."""


def protocol_notices(packages, keys):
    """O código gerado dos XML do Wayland leva o aviso de cada protocolo, que não está no LICENSE do crate."""
    notices = {}
    for key in keys:
        if not key[0].startswith('wayland-'):
            continue
        for root, dirs, files in os.walk(os.path.dirname(packages[key]['manifest_path'])):
            dirs.sort()
            for name in sorted(files):
                if not name.endswith('.xml'):
                    continue
                with open(os.path.join(root, name), encoding='utf-8') as fh:
                    found = re.search(r'<copyright>(.*?)</copyright>', fh.read(), re.DOTALL)
                if found:
                    text = found.group(1).replace('<![CDATA[', '').replace(']]>', '')
                    text = '\n'.join(line.strip() for line in text.strip().splitlines())
                    notices.setdefault(text, []).append(name)
    return sorted(notices.items(), key=lambda item: item[1])


def main():
    meta = json.loads(cargo('metadata', '--format-version', '1'))
    packages = {(p['name'], p['version']): p for p in meta['packages']}
    # quem não traz o texto no pacote usa o de outro com a mesma licença
    fallback = {'BSL-1.0': license_files(next(p for (n, _), p in packages.items() if n == 'error-code'))}
    texts, listed = {}, []
    for key in used():
        package = packages[key]
        label = f'{key[0]} {key[1]} ({package["license"]})'
        listed.append(f'{label}  {package["repository"] or ""}'.rstrip())
        for text in license_files(package) or fallback[package['license']]:
            texts.setdefault(text, []).append(label)

    with open(os.path.join(HERE, 'fontes', 'OFL.txt'), encoding='utf-8') as fh:
        font = fh.read().strip()
    rule = '\n' + '=' * 100 + '\n'
    out = ['Programas e fonte de terceiros que vão dentro do instalador das traduções pt-BR.',
           'Feito também com a biblioteca padrão do Rust (MIT ou Apache-2.0, https://github.com/rust-lang/rust).',
           'Gerado por licencas.py; não editar à mão.', '', *listed, rule, font]
    out += [rule, CANTARELL]
    for text, labels in sorted(texts.items(), key=lambda item: item[1]):
        out += [rule, 'Usado por: ' + ', '.join(labels), '', text]
    for text, names in protocol_notices(packages, used()):
        out += [rule, 'Protocolos do Wayland: ' + ', '.join(names), '', text]
    with open(os.path.join(HERE, 'LGPL-2.1.txt'), encoding='utf-8') as fh:
        out += [rule, LGPL, '', fh.read().strip()]
    with open(os.path.join(HERE, 'LICENCAS-DE-TERCEIROS.txt'), 'w', encoding='utf-8', newline='\n') as fh:
        fh.write('\n'.join(out) + '\n')
    print(len(listed), 'pacotes')


main()
