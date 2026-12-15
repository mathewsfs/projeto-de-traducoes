"""Contas do `kotor1-ptbr jogar`: valores do swkotor.ini, monitor de saída e resolução interna."""
import re


def set_ini(data, values):
    """Troca o valor de cada chave no swkotor.ini (bytes, linhas CRLF) e devolve o novo conteúdo."""
    for key, value in values.items():
        data, n = re.subn(rb'(?m)^' + re.escape(key.encode()) + rb'=[^\r\n]*', f'{key}={value}'.encode(), data, count=1)
        if n != 1:
            raise ValueError(f'chave {key} não existe no swkotor.ini')
    return data


def monitor(listmonitors, wanted):
    """(índice, nome, largura, altura) do monitor pedido na saída do `xrandr --listmonitors`; sem ele, o primeiro."""
    found = [(int(i), name, int(w), int(h)) for i, w, h, name in
             re.findall(r'^\s*(\d+):\s+\S+\s+(\d+)/\d+x(\d+)/\d+\S*\s+(\S+)\s*$', listmonitors, re.M)]
    return next((m for m in found if m[1] == wanted), found[0] if found else None)


def internal_size(out_w, out_h, height):
    """Resolução interna para `height` linhas na proporção do monitor: a mesma conta do gs4k, que monta o gamescope."""
    if out_h >= height:
        return out_w, out_h
    return (height * out_w // out_h + 1) // 2 * 2, height
