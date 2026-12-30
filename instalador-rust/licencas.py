"""Junta as licenças do que vai dentro do programa (dependências do Cargo.lock nos dois sistemas e a Noto Sans)
em LICENCAS-DE-TERCEIROS.txt, que acompanha o pacote. Rodar depois de mudar dependência: python3 licencas.py"""
import json
import os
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
    for text, labels in sorted(texts.items(), key=lambda item: item[1]):
        out += [rule, 'Usado por: ' + ', '.join(labels), '', text]
    with open(os.path.join(HERE, 'LICENCAS-DE-TERCEIROS.txt'), 'w', encoding='utf-8', newline='\n') as fh:
        fh.write('\n'.join(out) + '\n')
    print(len(listed), 'pacotes')


main()
