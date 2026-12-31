# ![Console Mode](assets/console-mode-cover.svg)

[English](README.md) · Português (Brasil) · [Español](README.es-ES.md) · [Deutsch](README.de-DE.md) · [Français](README.fr-FR.md) · [Русский](README.ru-RU.md)

**Jogue na TV. Ao sair, tenha sua mesa de volta.** O Console Mode troca as telas e o áudio, abre seu iniciador e restaura a configuração do PC quando a sessão termina.

[**↓ Estável 1.7.1**](https://github.com/lippdev/consolemode/releases/tag/v1.7.1)　·　[**Testar a Beta 5**](https://github.com/lippdev/consolemode/releases/tag/v2.0.0-beta.5)　·　[Site oficial](https://filipemoreira.dev/console-mode?lang=pt)

![Windows 10 / 11](https://img.shields.io/badge/Windows-10%20%2F%2011-263745?style=flat-square)
[![GitHub Stars](https://img.shields.io/github/stars/lippdev/consolemode?style=flat-square&color=62efbb&label=Stars)](https://github.com/lippdev/consolemode/stargazers)
[![AGPL-3.0](https://img.shields.io/badge/License-AGPL--3.0-263745?style=flat-square)](LICENSE)
[![Apoiar o projeto no Ko-fi](assets/ko-fi-badge.svg)](https://ko-fi.com/lippdev)

[![Console Mode 2.0 · Assistir à demonstração](assets/console-mode-2-preview.webp)](assets/console-mode-2.mp4?raw=true)

[▶ Assistir à demonstração · 1:26 · 1440p](assets/console-mode-2.mp4?raw=true)

## Novidades da beta para Windows

Na Beta 5, use **F11** para alternar a **tela cheia sem bordas** ou escolha **Sistema → Aparência → Janela e tema → Modo de exibição**. O Console Mode lembra sua escolha. A atualização também traz japonês, coreano, chinês simplificado e tradicional, tours guiados e um formulário de feedback no app.

Fixe jogos recentes da Steam na tela inicial, alterne entre janelas com o direcional e escolha a saída HDMI da TV mesmo com a tela desativada no Windows.

> O instalador principal **substitui a 1.7.1**. Se você usa a beta principal da 2.0, atualize em **Sistema → Atualizações**. Se instalou uma prévia em paralelo com a 1.7.1, mantenha essa instalação para continuar usando as duas versões.

### Memória em repouso

Nas medições durante o desenvolvimento, o consumo em repouso caiu de cerca de 200 MB em C# para 60 MB com Rust e GPUI. O resultado varia conforme o PC.

![Memória em repouso · C# ≈ 200 MB · Rust + GPUI ≈ 60 MB](assets/idle-ram.svg)

### Planos para Linux

O primeiro lançamento é para Windows. Queremos testar o KDE Plasma com Wayland, começando pelo CachyOS. Conte quais telas e controles você usa na [#74](https://github.com/lippdev/consolemode/issues/74).

## Download

Baixe a **[1.7.1](https://github.com/lippdev/consolemode/releases/tag/v1.7.1)**, a versão estável mais recente:

- **`ConsoleMode-Setup-x64.exe`** (recomendado): instala por usuário, sem admin, e se atualiza sozinho.
- **`ConsoleMode-Portable-x64.exe`**: um único exe que guarda os dados ao lado dele.
- Ou pelo winget: `winget install lippdev.ConsoleMode`

Está na 1.6? O app oferece a atualização e mantém suas configurações. Prefere a interface antiga, com o modo Desktop? Baixe o **Console Mode Legacy** (`ConsoleModeLegacy-Setup-x64.exe` ou `ConsoleModeLegacy-Portable-x64.exe`) na [release 1.7.0](https://github.com/lippdev/consolemode/releases/tag/v1.7.0). O Legacy é baseado na 1.6.2 e compartilha os ajustes com a versão atual. Ele deixou de receber correções e atualizações.

Quer testar o que vem aí antes de todo mundo? Ligue Sistema → App → "Receber versões de teste (beta)".

Windows 10 ou 11, com [Steam](https://store.steampowered.com/) (Big Picture), [Playnite](https://playnite.link/) ou o app Xbox. O [RTSS](https://www.guru3d.com/files-details/rtss-rivatuner-statistics-server-download.html) é opcional, para o limite de FPS e o contador de FPS.

## Como funciona

1. Abra o app e escolha a tela onde você joga. As outras desligam.
2. Clique em **Jogar agora**, ou use o atalho de 1 clique na Área de Trabalho. Na primeira vez numa tela nova, a TV pergunta "Está vendo esta tela?" e desfaz tudo sozinha se ninguém responder.
3. Saia do Big Picture ou do Playnite e tudo volta: telas, áudio, resolução.

Prefere o sofá? Com o app na bandeja, segure o seu atalho do controle e ele começa dali.

Os atalhos do controle são você quem escolhe: nenhum vem ligado, o tour da primeira abertura mostra onde escolhê-los (Sistema → Controle). Nenhum botão pode servir para duas ações.

| Atalho no controle | Faz | Sugestão |
|---|---|---|
| Segurar o seu atalho de **abrir** | Entra no modo console a partir da bandeja | **Home** (Xbox / PS) |
| Segurar o seu atalho do **menu** | Menu sobre o jogo: janelas abertas, explorador de arquivos, volume, resolução, áudio, FPS, HDR, sair | **Select + Y** (Create + △) |
| Segurar o seu atalho de **voltar ao PC** | Volta para o PC | **Start + Select** (Options + Create) |

## Recursos

- Esconde as outras telas **desconectando**, com **cortinas pretas** ou por **DDC/CI**, tudo pelas APIs do próprio Windows: nenhuma ferramenta de terceiros para telas ou áudio vem embutida
- **Resolução e Hz** por tela, **HDR**, **VRR** e **limite de FPS** (RTSS) enquanto você joga
- **Contador de FPS** sobre o jogo (RTSS) num card em três tamanhos: apenas FPS, compacto (uso de CPU, GPU e RAM), detalhado (clocks, temperatura da GPU e memória) ou do seu jeito
- O áudio vai para a TV (ou qualquer saída) e volta depois
- [Liga a TV e troca para a entrada do PC](docs/GUIDE.pt-BR.md#controle-da-tv) (Google TV / Android TV pela rede), e pode executar um comando antes de colocá-la em espera ao voltar ao PC
- Oculta os **ícones da área de trabalho** durante a sessão se você ativar a opção e restaura a visibilidade anterior ao voltar ao PC
- Abre **Steam Big Picture**, **Playnite em tela cheia** ou o **Modo Xbox**, e manda a Steam para a bandeja ao voltar ao PC
- **Menu da sessão** sobre o jogo: troque ou feche as janelas abertas, mude volume, resolução, áudio, FPS e HDR, esconda o cursor do mouse ou mova-o com o controle e navegue pelos seus arquivos com o [ControlFS](https://github.com/nextestudios/ControlFS) e pela web com o [JoyChromium](https://github.com/lippdev/joychromium)
- Uma interface no estilo dos consoles, feita para a TV, que também funciona com mouse e teclado (tela cheia, controles Xbox e PlayStation, abas no LB/RB, um papel de parede próprio ou as capas da sua Steam como plano de fundo), com um tour guiado na primeira vez que você abre
- **Seus aplicativos** como iniciadores: qualquer `.exe` (RetroArch, outro launcher…) vira um bloco no Início
- **Perfis por jogo** para os jogos da Steam (resolução, HDR, limite de FPS e áudio) e a bateria do controle na tela
- Devolve os **ícones da área de trabalho** e o **ponteiro do mouse** ao lugar, pode deixar o controle **acordar o PC** e restaura a mesa na próxima abertura se uma sessão for interrompida
- Automação com os links `consolemode://start` / `stop` / `menu` (Stream Deck, scripts) e uma [API de controle local](docs/GUIDE.pt-BR.md#api-de-controle-local)
- Português, inglês, espanhol, alemão, francês e russo

## Novidades da 1.7.1

- **O controle de Google TV e Android TV voltou:** ligue a TV e troque para a entrada do PC ao iniciar a sessão. Ao voltar, você pode executar um comando antes de colocar a TV em espera.
- **Oculte os ícones da área de trabalho durante a sessão:** o app restaura a visibilidade anterior ao voltar ao PC.
- **Melhorias nos controles:** leitura de bateria pelo Windows para controles Bluetooth quando disponível, suporte a botões centrais HID e mais detalhes em **Testar controle**.
- **Correções na sessão:** a seleção do iniciador é mantida ao trocar de aba, conectar um controle volta a iniciar a sessão com o app na bandeja e os modos de TV a 59 e 59,94 Hz são tratados corretamente.
- O canal de testes do app oferece apenas betas.

<details>
<summary>1.7.0 · 1.6</summary>

## Novidades da 1.7.0

- **Uma interface só, com cara de console:** seus iniciadores numa fileira com os logos oficiais, a fonte Inter, o fundo Aurora, uma abertura com som e um tour guiado na primeira vez. Funciona com controle, mouse e teclado; a interface Desktop continua no Legacy
- **Seus aplicativos no Início:** adicione qualquer `.exe` pelo **+**, quantos quiser, e tire um deles pelo próprio bloco
- **Perfis por jogo:** cada jogo da Steam lembra a própria resolução, HDR, limite de FPS e áudio, salvos pelo menu da sessão
- **Menu da sessão em qualquer lugar:** o atalho do menu abre sem iniciar uma sessão, para usar o PC do sofá, e um atalho novo abre a visão de tarefas do Windows
- **JoyChromium no menu da sessão:** o navegador para a TV que se usa com o controle abre por cima do jogo e se instala por ali mesmo se faltar
- **A mesa volta inteira:** os ícones da área de trabalho e o ponteiro do mouse voltam ao lugar e, se o app ou o PC cair no meio da sessão, a próxima abertura restaura tudo
- **Acordar o PC pelo controle**, a bateria do controle na tela e a mesma cara em qualquer escala do Windows, de 1080p a 4K
- **Console Mode Legacy** estreou na 1.7.0 para quem prefere a interface antiga

## Novidades da 1.6

- **Interface Console redesenhada:** abas Início, Sessão e Sistema no LB/RB, blocos das telas, as capas da sua Steam como plano de fundo e sons da interface
- **Menu da sessão como o overlay do Steam:** tela cheia sobre o jogo, com as janelas abertas no meio (um Alt+Tab para o controle)
- **Explorador de arquivos embutido:** o ControlFS abre pelo menu da sessão, e é instalado dali mesmo se faltar
- **Contador de FPS** sobre o jogo pelo RTSS, com os estilos Compacto, Detalhado e Personalizado
- **Seus atalhos, seus botões:** escolha os botões do controle que abrem o Console Mode, o menu da sessão e a volta ao PC
- **Só código do projeto:** telas e áudio pelas APIs do Windows, sem as ferramentas da NirSoft
- A Steam vai para a bandeja ao voltar ao PC, o layout da mesa volta idêntico (monitores em retrato também) e o Playnite demorando para abrir não encerra mais a sessão

Todos os detalhes nas [notas da versão](https://github.com/lippdev/consolemode/releases/tag/v1.7.1) e no [changelog](CHANGELOG.md) · [notes in English](CHANGELOG.en-US.md).

</details>

## Mais

- [Guia](docs/GUIDE.pt-BR.md): modos e restauração, API de controle, HDR/VRR/FPS, solução de problemas, compilar
- **Feedback:** Sistema → Atalho, ajuda e dados → Enviar feedback no app, ou [este formulário](https://github.com/lippdev/consolemode/issues/new?template=feedback.yml). Uma ⭐ ajuda outros jogadores de sofá a encontrar o projeto.
- **Traduções:** corrija um texto ou traga o seu idioma pelo [guia de tradução](docs/TRANSLATING.md) (em inglês); não precisa de Windows.
- As versões ainda não são assinadas, então o Windows SmartScreen ou um antivírus pode avisar sobre o download; o código está todo aqui.

Licença [GNU Affero General Public License v3.0 only](LICENSE) · [Avisos de terceiros](THIRD_PARTY_NOTICES.md) · [Política de assinatura de código](docs/CODE_SIGNING.md)

## Apoie o projeto

O Console Mode é gratuito. Se ficou mais fácil jogar na sua TV e você quiser me pagar um café, visite [ko-fi.com/lippdev](https://ko-fi.com/lippdev). Seu apoio ajuda a pagar as ferramentas de IA que uso para desenvolver o app.

[![QR Code para apoiar o projeto no Ko-fi](assets/ko-fi-qr.svg)](https://ko-fi.com/lippdev)

## Histórico de estrelas

[![Histórico de estrelas](https://api.star-history.com/svg?repos=lippdev/consolemode&type=Date)](https://www.star-history.com/#lippdev/consolemode&Date)
