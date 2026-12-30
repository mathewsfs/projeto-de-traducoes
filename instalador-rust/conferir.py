"""Confere o executável pronto e sai com erro se algo estiver fora: python conferir.py <arquivo> [caminho proibido...]
Nos dois: nenhum caminho da máquina que montou. No .exe: só DLL do Windows (nada do Visual C++), sem console, com
ícone, versão e manifesto sem pedir administrador, DLLs importadas só do System32. No Linux: só as bibliotecas esperadas e a glibc até a da 22.04.
O .exe precisa do pefile; o do Linux, do readelf e do objdump."""
import os
import re
import subprocess
import sys

LINUX_LIBRARIES = {'libc.so.6', 'libm.so.6', 'libgcc_s.so.1', 'ld-linux-x86-64.so.2', 'libdl.so.2',
                   'libpthread.so.0', 'librt.so.1'}
NEWEST_GLIBC = (2, 35)  # a do Ubuntu 22.04: daí para cima o programa roda
VISUAL_CPP = re.compile(r'vcruntime|msvcp|msvcr\d|concrt|vcomp|ucrtbase|api-ms-win-crt')


def machine_paths(data, extra):
    """Os caminhos desta máquina que aparecem no arquivo, com as duas barras, em UTF-8 e UTF-16."""
    here = os.path.dirname(os.path.realpath(__file__))
    names = ('GITHUB_WORKSPACE', 'RUNNER_TEMP', 'HOME', 'USERPROFILE', 'CARGO_HOME', 'RUSTUP_HOME')
    paths = {os.path.dirname(here), *extra, *(os.environ.get(name, '') for name in names)}
    text = data.lower()
    found = []
    for path in sorted(p for p in paths if len(p) > 4):
        for variant in sorted({path, path.replace('\\', '/'), path.replace('/', '\\')}):
            lower = variant.lower()
            if lower.encode() in text or lower.encode('utf-16-le') in text:
                found.append(variant)
    return found


def check_windows(path):
    import pefile
    pe = pefile.PE(path)
    problems = []
    if pe.OPTIONAL_HEADER.Subsystem != pefile.SUBSYSTEM_TYPE['IMAGE_SUBSYSTEM_WINDOWS_GUI']:
        problems.append('abre com console')
    imports = [entry.dll.decode().lower() for table in ('DIRECTORY_ENTRY_IMPORT', 'DIRECTORY_ENTRY_DELAY_IMPORT')
               for entry in getattr(pe, table, [])]
    print('DLLs:', ', '.join(sorted(imports)))
    system = os.path.join(os.environ.get('SystemRoot', r'C:\Windows'), 'System32')
    for dll in imports:
        if VISUAL_CPP.search(dll):
            problems.append(f'depende do Visual C++: {dll}')
        elif not dll.startswith(('api-ms-win-', 'ext-ms-')) and not os.path.isfile(os.path.join(system, dll)):
            problems.append(f'DLL que não é do Windows: {dll}')
    if not imports:
        problems.append('não li a tabela de DLLs')
    config = getattr(pe, 'DIRECTORY_ENTRY_LOAD_CONFIG', None)
    if getattr(getattr(config, 'struct', None), 'DependentLoadFlags', 0) != 0x800:
        problems.append('as DLLs importadas podem vir da pasta do programa (falta /DEPENDENTLOADFLAG:0x800)')

    resources = {}
    for kind in getattr(getattr(pe, 'DIRECTORY_ENTRY_RESOURCE', None), 'entries', []):
        data = kind.directory.entries[0].directory.entries[0].data.struct
        resources[kind.id] = pe.get_data(data.OffsetToData, data.Size)
    for number, name in ((14, 'ícone'), (16, 'informação de versão'), (24, 'manifesto')):
        if number not in resources:
            problems.append(f'sem {name}')
    manifest = resources.get(24, b'')
    if manifest and (b'asInvoker' not in manifest or b'requireAdministrator' in manifest):
        problems.append('o manifesto não é o que pede o usuário comum')
    if 'Traduções pt-BR'.encode('utf-16-le') not in resources.get(16, b''):
        problems.append('a informação de versão não é a nossa')
    return problems


def run(*command):
    return subprocess.run(command, capture_output=True, text=True, check=True, env=dict(os.environ, LC_ALL='C')).stdout


def check_linux(path):
    needed = re.findall(r'\(NEEDED\).*\[(.+)\]', run('readelf', '-d', path))
    versions = {tuple(int(n) for n in v.split('.')) for v in re.findall(r'GLIBC_([0-9.]+)', run('objdump', '-T', path))}
    print('bibliotecas:', ', '.join(needed))
    newest = max(versions, default=(0,))
    print('glibc exigida:', '.'.join(map(str, newest)))
    problems = [f'biblioteca não esperada: {name}' for name in needed if name not in LINUX_LIBRARIES]
    if not needed or not versions:
        problems.append('não li as bibliotecas')
    if newest > NEWEST_GLIBC:
        problems.append('exige glibc mais nova que ' + '.'.join(map(str, NEWEST_GLIBC)))
    return problems


def main():
    path, extra = sys.argv[1], sys.argv[2:]
    with open(path, 'rb') as fh:
        data = fh.read()
    check = check_windows if data[:2] == b'MZ' else check_linux if data[:4] == b'\x7fELF' else None
    if check is None:
        sys.exit(f'{path}: não é um executável')
    problems = [f'caminho desta máquina no arquivo: {found}' for found in machine_paths(data, extra)] + check(path)
    for problem in problems:
        print('ERRO:', problem)
    if problems:
        sys.exit(1)
    print('ok:', path)


main()
