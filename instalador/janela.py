"""A janela do instalador (tkinter): escolhe o jogo e a pasta, mostra a situação, instala e volta ao original."""
import os
import tkinter
import tkinter.font
from tkinter import filedialog, ttk

from instalador import __version__, deteccao, nucleo
from instalador.jogos import kotor1, spacemarine

GAMES = (kotor1.GAME, spacemarine.GAME)
# cores de instalador clássico: face cinza, campos brancos, seleção azul-marinho
FACE, FIELD, INK, PATH_INK = '#d4d0c8', '#ffffff', '#000000', '#404040'
SELECT, ERROR, OFF = '#0a246a', '#800000', '#6e6a63'
ERRORS = ('nao_e_o_jogo', 'desconhecido')  # situações em que a pasta não serve


def px(widget, size):
    """Medida desenhada para 96 dpi, convertida para a escala da tela."""
    return round(size * widget.winfo_fpixels('1i') / 96)


def style(root):
    """Visual dos anos 90, igual no Windows e no Linux: o tema 'alt' vem no Tk e aceita as cores."""
    for name in ('TkDefaultFont', 'TkTextFont'):
        tkinter.font.nametofont(name, root).configure(size=10)  # em pontos: cresce junto com a escala
    root.winfo_toplevel().configure(background=FACE)
    s = ttk.Style(root)
    s.theme_use('alt')
    s.configure('.', background=FACE, foreground=INK, fieldbackground=FIELD, troughcolor='#e9e7e3',
                selectbackground=SELECT, selectforeground=FIELD, focuscolor=INK, font='TkDefaultFont')
    s.map('.', background=[('disabled', FACE), ('active', FACE)], foreground=[('disabled', OFF)])
    s.configure('TButton', padding=(px(root, 10), px(root, 3)), focusthickness=px(root, 1))
    s.configure('TEntry', padding=px(root, 3))
    s.configure('TCombobox', padding=px(root, 3), arrowsize=px(root, 14))
    s.configure('Vertical.TScrollbar', arrowsize=px(root, 16), width=px(root, 16))
    # seletor com foco: fundo azul, como na época
    s.map('TCombobox', fieldbackground=[('readonly', 'focus', SELECT), ('readonly', FIELD)],
          foreground=[('readonly', 'focus', FIELD)], selectbackground=[('readonly', 'focus', SELECT), ('readonly', FIELD)],
          selectforeground=[('readonly', 'focus', FIELD), ('readonly', INK)])
    for option, value in (('background', FIELD), ('foreground', INK), ('selectBackground', SELECT),
                          ('selectForeground', FIELD), ('font', 'TkDefaultFont')):
        root.option_add(f'*TCombobox*Listbox.{option}', value)  # a lista aberta é uma janela à parte


class TextBox(ttk.Frame):
    """Texto só de leitura, que dá para selecionar e copiar, com a altura do conteúdo (rola se não couber)."""

    def __init__(self, parent):
        super().__init__(parent, relief='sunken', borderwidth=px(parent, 2), padding=px(parent, 1))
        font = tkinter.font.nametofont('TkDefaultFont')
        bold = font.copy()
        bold.configure(weight='bold')
        self.text = tkinter.Text(self, width=1, height=1, wrap='word', font=font, relief='flat', borderwidth=0,
                                 highlightthickness=px(self, 2), highlightcolor=INK, highlightbackground=FIELD,
                                 padx=px(self, 10), pady=px(self, 8), background=FIELD, foreground=INK,
                                 selectbackground=SELECT, selectforeground=FIELD, inactiveselectbackground=SELECT,
                                 takefocus=True, cursor='xterm')
        self.text.tag_configure('heading', font=bold, spacing1=px(self, 6))
        self.text.tag_configure('path', lmargin1=px(self, 18), lmargin2=px(self, 18), foreground=PATH_INK)
        self.text.tag_configure('error', font=bold, foreground=ERROR, relief='solid', borderwidth=px(self, 1))
        self.text.tag_raise('sel')  # a seleção continua legível sobre as cores acima
        self.bar = ttk.Scrollbar(self, command=self.text.yview)
        self.text.configure(yscrollcommand=self.scrolled, state='disabled')
        self.text.bind('<Button-1>', lambda e: self.text.focus_set())  # no Windows a seleção só aparece com foco
        self.text.bind('<Control-a>', lambda e: self.text.tag_add('sel', '1.0', 'end-1c') or 'break')
        self.text.bind('<Configure>', lambda e: self.fit())
        self.columnconfigure(0, weight=1)
        self.rowconfigure(0, weight=1)
        self.text.grid(row=0, column=0, sticky='nsew')

    def scrolled(self, first, last):
        self.bar.set(first, last)
        if float(first) > 0 or float(last) < 1:
            self.bar.grid(row=0, column=1, sticky='ns')
        else:
            self.bar.grid_remove()

    def show(self, content, failed=False):
        self.text.configure(state='normal')
        self.text.delete('1.0', 'end')
        for number, line in enumerate(content.split('\n')):
            tag = 'path' if line.startswith('    ') else 'heading' if line.endswith(':') else ''
            if failed and number == 0:
                tag = 'error'
            self.text.insert('end', line.strip() + '\n', tag)
        self.text.delete('end-2c', 'end')
        self.text.configure(state='disabled')
        self.bar.grid_remove()
        self.text.yview_moveto(0)
        self.fit()

    def fit(self):
        if self.text.winfo_width() <= 1:  # ainda sem largura: o <Configure> chama de novo
            return
        pixels = self.text.count('1.0', 'end', 'update', 'ypixels') or 0
        pixels = pixels[0] if isinstance(pixels, tuple) else pixels
        line = tkinter.font.nametofont('TkDefaultFont').metrics('linespace')
        # o que sobra da tela depois do resto da janela, da barra de título e da barra do sistema
        others = self.winfo_toplevel().winfo_reqheight() - self.text.winfo_reqheight()
        room = self.winfo_screenheight() - others - px(self, 80)
        height = max(3, min(-(-pixels // line), room // line))
        if int(self.text.cget('height')) != height:
            self.text.configure(height=height)


class Window:
    def __init__(self, root, games, find=deteccao.find, data=None, running=nucleo.game_running):
        self.games, self.find, self.data, self.running = games, find, data, running
        self.game_var, self.folder_var = tkinter.StringVar(root), tkinter.StringVar(root)
        self.status_var, self.details_var, self.result_var = (tkinter.StringVar(root) for _ in range(3))

        style(root)
        gap, wide = px(root, 6), px(root, 14)
        frame = ttk.Frame(root, padding=wide)
        frame.grid(sticky='nsew')
        root.columnconfigure(0, weight=1)
        root.rowconfigure(0, weight=1)
        frame.columnconfigure(0, weight=1)
        ttk.Label(frame, text='Jogo:').grid(row=0, column=0, sticky='w')
        self.combo = ttk.Combobox(frame, textvariable=self.game_var, values=[g.title for g in games], state='readonly')
        self.combo.grid(row=1, column=0, columnspan=2, sticky='ew', pady=(px(root, 2), wide))
        ttk.Label(frame, text='Pasta do jogo:').grid(row=2, column=0, sticky='w')
        # o campo vem antes do botão também na ordem do Tab
        self.entry = ttk.Entry(frame, textvariable=self.folder_var, width=70)
        self.entry.grid(row=3, column=0, sticky='ew', pady=(px(root, 2), 0))
        self.entry.bind('<FocusOut>', lambda e: self.entry.selection_clear())
        self.entry.bind('<Configure>', lambda e: self.entry.xview_moveto(1))  # caminho comprido: mostra o fim
        self.browse_btn = ttk.Button(frame, text='Procurar…', command=self.browse, width=-12)
        self.browse_btn.grid(row=3, column=1, sticky='ns', padx=(gap, 0), pady=(px(root, 2), 0))
        # a borda vermelha marca o erro sem depender só da cor
        self.status = tkinter.Label(frame, textvariable=self.status_var, justify='left', anchor='w', background=FACE,
                                    font=self.bold(), padx=px(root, 13), pady=px(root, 3), borderwidth=0,
                                    highlightthickness=px(root, 2), highlightbackground=FACE)
        self.status.grid(row=4, column=0, columnspan=2, sticky='ew', pady=(wide, gap))
        self.status.bind('<Configure>', lambda e: self.status.configure(wraplength=e.width - px(root, 34)))
        # a mesma caixa mostra o que vai acontecer e, depois do clique, o que foi feito
        self.box = TextBox(frame)
        self.box.grid(row=5, column=0, columnspan=2, sticky='nsew')
        frame.rowconfigure(5, weight=1)
        ttk.Separator(frame).grid(row=6, column=0, columnspan=2, sticky='ew', pady=(wide, px(root, 10)))
        buttons = ttk.Frame(frame)
        buttons.grid(row=7, column=0, columnspan=2, sticky='ew')
        buttons.columnconfigure(0, weight=1)  # assinatura à esquerda, botões à direita
        small = tkinter.font.nametofont('TkDefaultFont').copy()
        small.configure(size=9)
        self.signature = ttk.Label(buttons, text='Um projeto by Fluxora', font=small, foreground=PATH_INK)
        self.signature.font = small  # sem a referência o Tk apaga a fonte
        self.signature.grid(row=0, column=0, sticky='w', padx=(0, wide))
        self.install_btn = ttk.Button(buttons, text='Instalar tradução', command=lambda: self.act(nucleo.install),
                                      width=-18)
        self.uninstall_btn = ttk.Button(buttons, text='Voltar ao original', command=lambda: self.act(nucleo.uninstall),
                                        width=-18)
        self.install_btn.grid(row=0, column=1, padx=(0, gap))
        self.uninstall_btn.grid(row=0, column=2)
        for button in (self.browse_btn, self.install_btn, self.uninstall_btn):
            button.bind('<Return>', lambda e: e.widget.invoke())
            button.bind('<KP_Enter>', lambda e: e.widget.invoke())
            button.bind('<FocusIn>', lambda e: self.mark_default(e.widget))
            button.bind('<FocusOut>', lambda e: self.mark_default(None))

        found = next(((g, d) for g in games for d in [find(g)] if d), (games[0], ''))
        self.game_var.set(found[0].title)
        self.folder_var.set(found[1])
        self.refresh()
        (self.install_btn if self.install_btn.instate(['!disabled']) else self.browse_btn).focus_set()
        self.game_var.trace_add('write', lambda *_: self.folder_var.set(self.find(self.game) or ''))
        self.folder_var.trace_add('write', lambda *_: self.refresh())

    def bold(self):
        font = tkinter.font.nametofont('TkDefaultFont').copy()
        font.configure(size=11, weight='bold')
        self.bold_font = font  # sem a referência o Tk apaga a fonte
        return font

    def mark_default(self, focused):
        """A borda de botão padrão segue o foco; sem botão em foco, fica no de instalar."""
        for button in (self.browse_btn, self.install_btn, self.uninstall_btn):
            chosen = button is (focused or self.install_btn) and button.instate(['!disabled'])
            button.configure(default='active' if chosen else 'normal')

    @property
    def game(self):
        return next(g for g in self.games if g.title == self.game_var.get())

    @property
    def folder(self):
        return self.folder_var.get().strip().strip('"').strip()

    def browse(self):
        chosen = filedialog.askdirectory(title=f'Pasta do {self.game.title}', initialdir=self.folder or None)
        if chosen:
            self.folder_var.set(os.path.normpath(chosen))

    def refresh(self, result='', failed=False):
        st = nucleo.status(self.game, self.folder, self.data)
        self.status_var.set(st.message)
        self.details_var.set(nucleo.describe(self.game, self.folder, self.data))
        self.install_btn.state(['!disabled' if st.can_install else 'disabled'])
        self.uninstall_btn.state(['!disabled' if st.can_uninstall else 'disabled'])
        self.result_var.set(result)
        self.box.show(result or self.details_var.get(), failed)
        edge = ERROR if st.code in ERRORS else FACE
        self.status.configure(foreground=ERROR if st.code in ERRORS else INK, highlightbackground=edge,
                              highlightcolor=edge)
        self.mark_default(None)

    def act(self, action):
        done = []
        try:
            message = action(self.game, self.folder, self.data, running=self.running, done=done)
        except nucleo.InstallError as exc:
            self.refresh(self.failure(str(exc), done), failed=True)
        except Exception as exc:  # erro inesperado: mostrar em vez de sumir
            self.refresh(self.failure(f'Erro inesperado: {exc!r}', done), failed=True)
        else:
            self.refresh(self.success(action, message, done))

    def success(self, action, message, done):
        parts = [message, 'O que foi feito agora:', nucleo.report(done)]
        if action is nucleo.uninstall:
            parts += ['Nada foi criado nem apagado. A cópia do original e a anotação continuam guardadas em:',
                      f'    {self.data or nucleo.data_dir(self.game)}']
        else:
            if not any(c.role == 'copia' for c in done):
                parts.append('A cópia do original já estava guardada e não foi mexida.')
            parts.append('Nenhum outro arquivo foi criado ou alterado.')
        return '\n'.join(parts)

    def failure(self, message, done):
        if not done:
            return f'{message}\nNenhum arquivo foi criado ou alterado.'
        return '\n'.join([message, 'Antes de parar, o programa gravou:', nucleo.report(done),
                          'Nenhum outro arquivo ficou criado ou alterado.'])


def main():
    if os.name == 'nt':
        import ctypes
        try:
            ctypes.windll.shcore.SetProcessDpiAwareness(1)  # sem isso a janela sai borrada em tela com escala
        except (AttributeError, OSError):
            pass
    root = tkinter.Tk()
    root.title(f'Traduções pt-BR {__version__}')
    Window(root, GAMES)
    place(root)
    root.mainloop()


def place(root):
    """Centraliza; em tela baixa encosta no alto, para os botões não caírem para fora."""
    root.update_idletasks()
    screen_w, screen_h = root.winfo_screenwidth(), root.winfo_screenheight()
    top = 0 if screen_h < px(root, 1000) else screen_h // 10
    root.geometry(f'+{max(0, (screen_w - root.winfo_reqwidth()) // 2)}+{top}')
