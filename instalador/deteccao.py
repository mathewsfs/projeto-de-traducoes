"""Acha a pasta do jogo: bibliotecas da Steam e pastas conhecidas de outras lojas."""
import os
import re

from instalador import nucleo


def parse_vdf(text):
    """Caminhos das bibliotecas no libraryfolders.vdf (as barras do Windows vêm escapadas)."""
    return [p.replace('\\\\', '\\') for p in re.findall(r'"path"\s+"((?:[^"\\]|\\.)*)"', text)]


def steam_roots():
    if os.name != 'nt':
        return [os.path.expanduser(p) for p in ('~/.local/share/Steam', '~/.steam/steam',
                                                '~/.var/app/com.valvesoftware.Steam/.local/share/Steam')]
    import winreg
    roots = [r'C:\Program Files (x86)\Steam']
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r'Software\Valve\Steam') as key:
            roots.insert(0, os.path.normpath(winreg.QueryValueEx(key, 'SteamPath')[0]))
    except OSError:
        pass
    return roots


def steam_libraries(roots=None):
    found = []
    for root in steam_roots() if roots is None else roots:
        try:
            with open(os.path.join(root, 'steamapps', 'libraryfolders.vdf'), encoding='utf-8', errors='replace') as fh:
                found += [root] + parse_vdf(fh.read())
        except OSError:
            continue
    return list(dict.fromkeys(found))


def candidates(game, roots=None):
    steam = [os.path.join(lib, 'steamapps', 'common', game.steam_dir)
             for lib in steam_libraries(roots)] if game.steam_dir else []
    return steam + [os.path.expandvars(os.path.expanduser(p)) for p in game.other_dirs]


def find(game, roots=None):
    return next((d for d in candidates(game, roots) if nucleo.missing(game, d) is None), None)


def find_for_terminal(game, roots=None, data=None, translated_first=True):
    """Pasta para os comandos de terminal: a já traduzida ou, sem ela, as pastas fixas (Heroic) antes da Steam,
    que era o padrão dos comandos antigos."""
    dirs = candidates(game, roots)
    fixed = dirs[len(dirs) - len(game.other_dirs):]
    valid = [d for d in fixed + dirs if nucleo.missing(game, d) is None]
    if translated_first:
        for d in valid:
            if nucleo.status(game, d, data).code in ('traduzido', 'parcial'):
                return d
    return next(iter(valid), None)
