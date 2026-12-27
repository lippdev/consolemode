# Console Mode no CachyOS

[English](LINUX.md) · Português (Brasil)

Prévia experimental para Linux x86_64, com foco no KDE Plasma 6 em Wayland. A interface usa Rust, GPUI e SDL3. O pacote fica nos artefatos de validação da branch `feat/v2-linux-cachyos`. Ele tem ciclo de instalação próprio e não entra no canal de atualização do Windows.

## Instalação

1. Abra o [histórico da branch no GitHub Actions](https://github.com/lippdev/consolemode/actions?query=branch%3Afeat%2Fv2-linux-cachyos). Escolha **Console Mode 2 Linux** com todos os jobs verdes e confira o commit.
2. Entre na sua conta do GitHub, baixe **ConsoleMode-CachyOS-x86_64-…** e extraia o ZIP em uma pasta vazia. O artefato expira em 14 dias. Os artefatos `Linux-staging` e `Linux-UI` servem à validação.
3. No terminal dessa pasta, verifique a integridade e instale o pacote de prévia. Ele é local e sem assinatura.

```bash
sha256sum -c SHA256SUMS && sudo pacman -U ./consolemode-preview-*.pkg.tar.zst
```

Abra **Console Mode** pelo menu do Plasma ou execute `consolemode` como usuário comum. Para iniciar em tela cheia, use `consolemode --fullscreen` ou a ação **Abrir em tela cheia** do item no menu. Instale uma prévia posterior pelo mesmo comando na pasta da nova versão. Para desinstalar, encerre a sessão e use `sudo pacman -R consolemode-preview`. O perfil do usuário é preservado.

| Recurso | Requisito |
|---|---|
| Janela e interface | Sessão gráfica e driver Vulkan funcional para a GPU. O CI usa renderização por software. |
| Telas no Plasma 6 Wayland | `kscreen-doctor` do pacote `libkscreen`. |
| Telas no X11 nativo | `xorg-xrandr`. O app recusa o XWayland como controlador dos monitores físicos. |
| Áudio | `pactl` de `libpulse` com PipeWire Pulse ou PulseAudio. Alternativa com `pw-dump` e `wpctl` de PipeWire e WirePlumber. |
| Adicionar app pelo seletor | Portal de arquivos da sessão. No Plasma, `xdg-desktop-portal` e `xdg-desktop-portal-kde`. |
| Jogos | Steam nativa ou Flatpak já configurada. Heroic e Lutris aparecem quando detectados. |

## Primeira sessão

1. Confira `consolemode --list` se quiser ver os identificadores de conectores, modos e saídas de áudio. Essa consulta não abre jogos nem muda o desktop.
2. Em **Boas-vindas → Configurar sessão**, comece com **Não mudar** para tela e som. Salve e experimente abrir um app. No card **Adicionar app**, escolha um executável ou AppImage com permissão de execução. Ele só será executado quando você escolher **Jogar**. Remover o card mantém o arquivo.
3. Em **Sessão**, selecione a TV. Para manter só a TV ativa, escolha **Outras telas → Desligar na sessão**. Isso habilita **Imagem** com resoluções e frequências fornecidas pelo sistema. A opção automática preserva o modo atual ou usa o preferido da saída inativa. Modos ambíguos ficam de fora.
4. Selecione o áudio e salve. O app altera a saída padrão para novas reproduções. Aplicativos que já estiverem tocando podem continuar na saída anterior. O app não move fluxos de outras aplicações à força.
5. Ao jogar com uma tela selecionada, confirme a imagem em até **15 segundos**. Sem confirmação, o app desfaz a troca e não inicia o jogo. A configuração é verificada mais uma vez antes da abertura.
6. Para sair do Big Picture, encerre a sessão pelo Console Mode, pelo atalho do controle ou por `consolemode --stop`. A Steam permanece aberta. Para jogos iniciados diretamente, o fim da sessão pode ser detectado no log da Steam. Se o cliente não registrar o evento, use a saída manual. Um executável próprio é acompanhado até o processo iniciado terminar. Um iniciador que abre outro processo e sai pode encerrar a sessão antes do jogo. Heroic e Lutris são clientes compartilhados, então o processo deles não indica quando você terminou de jogar. Encerre essa sessão manualmente. O iniciador continua aberto.

| Ação | Teclado | Controle |
|---|---|---|
| Navegar e mudar valores | Setas | Direcional ou analógico esquerdo |
| Confirmar e voltar | Enter e Esc | A e B ou ✕ e ○ |
| Alternar Início e Sessão | Tab, Page Up ou Page Down | LB/RB ou L1/R1 |
| Atualizar dispositivos | F5 | X ou □ |
| Tela cheia | F11 | Y ou △ |
| Remover um app próprio | Delete e confirmação | Toque em View/Select e confirme |
| Encerrar a sessão | Volte à janela e pressione Esc | Segure View + Menu ou Create + Options por 1 s |

O mouse também navega pelos cards e ajusta os valores. `Ctrl+Q` pede o encerramento da janela. Durante uma sessão, o app solicita a restauração antes de sair.

## Terminal e recuperação

Use os IDs exatos de `--list`. Os nomes abaixo são exemplos. Os argumentos após o caminho de `--run` pertencem ao programa. Os seletores de uma chamada substituem as preferências salvas apenas nessa execução. Sem seletores, a sessão usa o perfil.

```bash
consolemode --list
consolemode --add "/home/meus-jogos/Emulador.AppImage"
consolemode --remove "/home/meus-jogos/Emulador.AppImage"
consolemode --start
consolemode --game 620
consolemode --display HDMI-A-1 --exclusive --mode 1920x1080@59.94 --audio NOME_DA_SAIDA --run /usr/bin/sleep 30
consolemode --recover
consolemode --recover --discard
```

Uma sessão pelo terminal continua em primeiro plano. Use outro terminal da mesma sessão gráfica para `consolemode --confirm` após verificar a imagem ou `consolemode --stop` para cancelar. Ao interromper um programa próprio, o app solicita o encerramento apenas do filho que abriu.

- Preferências e apps ficam em `$XDG_CONFIG_HOME/consolemode/`, normalmente `~/.config/consolemode/`. O idioma acompanha a sessão gráfica.
- Antes de mudar dispositivos, o app grava `$XDG_STATE_HOME/consolemode/session.json`, normalmente em `~/.local/state/consolemode/`. A trava impede duas sessões simultâneas. Os comandos locais usam um socket privado em `$XDG_RUNTIME_DIR/consolemode/`, com a pasta de estado como alternativa.
- Se o processo fechar inesperadamente, um processo auxiliar tenta restaurar a configuração. Se a sessão gráfica inteira for encerrada, a próxima abertura tenta recuperar o desktop. Reconecte os dispositivos originais e execute `consolemode --recover` no mesmo ambiente gráfico. Se algo continuar pendente, guarde o arquivo de recuperação. Ele protege a configuração anterior e impede outra troca até a recuperação.
- A restauração pode deixar de ser possível, por exemplo depois de remover de vez uma tela salva ou de trocar entre Wayland e X11. Tente `consolemode --recover` primeiro e depois execute `consolemode --recover --discard`. O comando apaga o arquivo de recuperação antigo e abre mão do layout e da saída de áudio salvos, então confira os dois nas configurações do sistema.
- Em ambientes Wayland sem suporte à troca de tela, use **Não mudar**. Espelhamento, transformações RandR arbitrárias, HDR, VRR, automação da TV, RTSS, FSE, controle de janelas e sobreposição do menu do Windows ficam fora desta prévia. O compositor decide o foco e a posição final da janela.

## Compilar e validar

Na raiz do repositório, use Rust estável, CMake, compilador C/C++, Python 3, pkg-config e as bibliotecas de desenvolvimento de Wayland, X11, Vulkan, fontes e áudio. Veja [as dependências do runner](../../build/linux/ci-deps.sh) e [o ambiente do CachyOS](../../build/linux/ci-cachyos-deps.sh). Os scripts de CI alteram um contêiner descartável. Não os execute no desktop.

```bash
cargo test --release --locked --workspace
cargo build --release --locked -p cm-app --bin ConsoleMode2
./target/release/ConsoleMode2 --list
bash build/linux/package.sh target/release/ConsoleMode2 dist/linux
```

O [workflow](../../.github/workflows/v2-linux.yml) usa o mesmo binário no Xvfb e em um contêiner do CachyOS, com KWin virtual e PipeWire. Os serviços da Steam, Flatpak e do seletor de arquivos são simulados nos testes de integração. A [lista de testes físicos](../TESTING.md) cobre o que fica fora dos runners.
