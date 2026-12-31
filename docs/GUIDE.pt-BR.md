# Guia do Console Mode

Detalhes que não cabem no [README](../README.pt-BR.md).

[English](GUIDE.md) · Português (Brasil) · [Español](GUIDE.es-ES.md) · [Deutsch](GUIDE.de-DE.md) · [Français](GUIDE.fr-FR.md) · [Русский](GUIDE.ru-RU.md)

## Modos e restauração

| Modo | Ao sair |
|------|---------|
| **Steam Big Picture** | Restauração automática (app na bandeja) |
| **Playnite tela cheia** | Restauração automática (app na bandeja) |
| **Modo Xbox** | Manual — *Restaurar agora*, menu da bandeja ou reabrir a janela |
| **Aplicativo personalizado** | Restauração automática quando o app (ou o processo escolhido para acompanhar) fecha |

Se o app fechar ou o PC desligar no meio de uma sessão, na próxima vez que o Console Mode abrir (também ao entrar no Windows, se ele inicia com o Windows) ele restaura tudo o que a sessão mudou: telas, áudio, RTSS, ícones da área de trabalho e o ponteiro, e avisa.

**Aplicativo personalizado** abre qualquer `.exe` que você escolher (RetroArch, outro launcher…) a partir da própria pasta, com argumentos opcionais, e move a janela dele para a tela de jogo. A sessão termina alguns segundos depois que esse processo fecha. Dá para adicionar quantos quiser: cada um vira um bloco no Início com o ícone do programa (**+ Adicionar app** no fim da fileira), e em Sistema dá para trocar ou remover o selecionado. Se o exe só abre outro programa e fecha (um launcher intermediário), o Console Mode passa a acompanhar esse programa sozinho; **Processo a acompanhar** só é preciso quando ele errar (digite ali o nome do processo do programa de verdade). Se o processo acompanhado nunca aparecer, a sessão continua até você encerrá-la (segurar Start + Select, o menu da sessão ou a bandeja).

**Navegador (JoyChromium)** fica fixo no menu da sessão, logo abaixo do explorador de arquivos ControlFS: o [JoyChromium](https://github.com/lippdev/joychromium), o navegador para a TV que se usa com o controle, abre em tela cheia por cima do jogo, na tela da sessão. Se ele não estiver instalado, o primeiro clique baixa a versão mais recente (conferida pelo SHA-256 do GitHub) e instala, e o próximo abre. Voltar ao PC com ele ainda aberto o tira da tela cheia e o deixa como janela, com as abas.

Também dá para restaurar a qualquer momento pela bandeja (*Restaurar setup* / *Mostrar janela*). Com cortinas pretas, **ESC** remove o overlay.

No menu da sessão há duas saídas. **Voltar ao PC** encerra a sessão e devolve telas, resolução, HDR, áudio e limite de FPS ao que eram; o app continua na bandeja. **Sair do Console Mode** faz o mesmo e depois fecha o app, então os atalhos do controle param até você abri-lo de novo. Na primeira vez que o menu abre, ele oferece um tour que explica cada opção; para vê-lo depois, aperte **Y** (△ no PlayStation) ou **F1** no menu, ou use **Sistema → App → Tour do menu da sessão**.

O menu também funciona **fora do modo console**, para usar o PC do sofá sem iniciar nada: com o Console Mode aberto (mesmo só na bandeja), o atalho do menu, o ícone da bandeja ou `consolemode://menu` o abrem na tela de jogo, se ela estiver ligada, ou na principal. Ali dá para trocar de janela, mexer no volume, na resolução, na saída de áudio e no HDR, abrir o ControlFS e o JoyChromium, esconder o cursor e controlar o mouse com o controle. O que você muda fica assim até ser trocado de novo, já que não há sessão para desfazer; o limite e o contador de FPS só aparecem numa sessão. Se o atalho atrapalhar algum jogo, desligue **Sistema → Controle → Menu da sessão fora do modo console** (a bandeja continua abrindo o menu).

O **atalho da visão de tarefas** faz pelo controle o que o Win + Tab faz: abre a visão de tarefas do Windows com todas as janelas abertas, numa sessão ou fora dela. Com ela aberta, o direcional ou o analógico esquerdo escolhe a janela (segurar repete), **A** abre e **B** fecha; o atalho de novo também fecha. Ele já vem ligado com **Select + X**; troque ou desligue em **Sistema → Controle → Atalho do controle para a visão de tarefas** (o botão Xbox sozinho também serve, segurado, se não estiver no atalho de abrir o Console Mode). Nas três primeiras vezes, um aviso mostra os botões antes de a visão abrir, porque nada aparece por cima dela. Com controle Xbox, quem move a seleção é o próprio Windows; com controle PlayStation, que o Windows não entende ali, é o Console Mode (desligue em **Navegar na visão de tarefas com controle PlayStation** se usar DS4Windows ou o Steam Input e os comandos se repetirem).

## A interface

**Na versão estável**, o Console Mode tem uma interface só, feita como a de um console: ocupa a tela toda e funciona com controle Xbox ou PlayStation, mouse ou teclado (clique numa aba ou use Page Up / Page Down; Enter e Esc fazem o papel de A e B). Na primeira vez que você abre, um tour guiado passa pelas abas, pelos iniciadores, pelo botão de jogar, pelas telas, pelos ajustes rápidos e pelos atalhos do controle; cada parada avança sozinha depois do tempo de ler (a barra embaixo do cartão mostra quanto falta), **A** avança na hora e **B** pula. Para ver de novo: **Sistema → App → Tutorial**. Enquanto carrega, o app mostra uma abertura com o logo e um som de entrada; qualquer botão pula, de vez em quando, de surpresa, vem uma inspirada no Xbox 360 ou no PS4, com o som do console; **Sistema → App** escolhe um estilo (o que acaba com as surpresas), mostra a abertura na hora e desliga a abertura ou só o som.

O **Início** mostra os seus iniciadores numa fileira no topo (Steam Big Picture, Playnite, modo Xbox): **A** num deles escolhe o que abre, e **Jogar agora** logo abaixo começa. O bloco **+** no fim adiciona um aplicativo seu; num deles, **☰** (OPTIONS no PlayStation) ou o botão direito do mouse abre o menu dele, com **Remover da Início**. A linha embaixo do nome diz onde você vai jogar e o que muda (áudio, resolução, FPS, HDR, VRR); o botão redondo ao lado de Jogar agora abre a **Sessão**, com as telas e os ajustes rápidos.

A aba **Sistema** lista as categorias à esquerda (Tela de jogo, Ao entrar no modo console, Controle, TV, Extras opcionais, App, Atalho, ajuda e dados, Outros apps do desenvolvedor). Passar por uma categoria mostra as opções dela à direita; **A** ou a direita entra nelas, e **B** ou a esquerda volta para as categorias.

Em **Sistema → Controle**, escolha o layout dos botões: **Automático**, **Xbox** ou **PlayStation**. A prévia e os nomes dos atalhos acompanham a escolha, que fica salva ao fechar o app. Isso muda os símbolos exibidos; as entradas do controle mantêm o mapeamento existente.

A aba **Sistema** reúne todos os ajustes, incluindo os atalhos do controle, Playnite, FPS personalizado, o layout do contador de FPS, os argumentos do aplicativo personalizado, o relatório de diagnóstico e a pasta de dados. Os valores permanecem salvos ao reabrir o app.

Abra a ação de atalho que deseja configurar, escolha **Definir** ou **Alterar**, segure a combinação desejada em um único controle e solte os botões. **Remover** desativa aquele atalho. Durante a captura, os botões não navegam pela interface; use **Cancelar** ou **Esc** para interrompê-la. Fora da captura, **B** volta do editor. Campos de endereço e FPS personalizado aceitam digitação por teclado.

Ao voltar do Big Picture, **Mandar a Steam para a bandeja ao voltar ao PC** fecha a janela do cliente e mantém a Steam em execução. Com a opção desligada, o cliente desktop fica aberto. As janelas da Steam são preservadas quando há jogo rodando ou não é possível verificar esse estado.

Trocar a tela principal pode fazer o Windows embaralhar os ícones da área de trabalho. **Devolver os ícones da área de trabalho ao lugar** (ligado por padrão) salva a posição deles antes da sessão e os coloca de volta depois que a mesa é restaurada. Não faz nada quando **Organizar ícones automaticamente** está ligado na área de trabalho, porque aí o próprio Windows os arruma.

**Tirar o ponteiro do mouse do caminho** (ligado por padrão): quando o iniciador aparece na TV, o ponteiro vai para o canto inferior direito da tela de jogo, e de novo alguns segundos depois, porque a Steam o recentraliza ao abrir o Big Picture. Ao voltar ao PC, ele volta para onde estava. Esconder o ponteiro de vez continua sendo uma escolha no menu da sessão.

**Acordar o PC pelo controle** deixa o adaptador sem fio Xbox, o Bluetooth ou o controle no cabo acordarem o PC da suspensão pelo botão central do controle. **Ativar** pede permissão de administrador ao Windows e marca *Permitir que este dispositivo ative o computador* nesses dispositivos. Não acorda o PC desligado ou em hibernação, e alguns PCs cortam a energia do Bluetooth ao suspender. Junto com **Entrar ao conectar um controle**, o PC já acorda no modo console.

**Perfis por jogo** dão a cada jogo da Steam sua própria resolução, HDR, limite de FPS e saída de áudio. Com o jogo rodando, abra o menu da sessão e escolha **Perfil do jogo → Salvar os ajustes atuais para…**: o que a tela de jogo usa naquele momento fica salvo. Da próxima vez que esse jogo abrir durante uma sessão, o Console Mode aplica o perfil e, quando o jogo fecha, a tela volta a ser como era. O jogo é detectado pela Steam, seja ele aberto pelo Big Picture, pelo Playnite ou pelo app Xbox. Os perfis salvos ficam em Sistema → Ao entrar no modo console → **Perfis por jogo**, onde dá para apagá-los.

## Tours, idiomas e feedback na beta do Windows

Abra **Sistema → Idioma** para trocar na hora. As dez opções incluem 日本語, 한국어, 简体中文 e 繁體中文. As duas variantes do chinês têm traduções próprias. Quem atualiza mantém o idioma do perfil.

**Primeiro acesso.** O tour completo apresenta o app em nove etapas, no seu ritmo. Use **A** ou Enter para avançar, **LB** ou a seta para a esquerda para voltar e **B** ou Esc para pular. Para rever, selecione **Boas-vindas** no Início e pressione **Y**.

**Atualização de uma beta anterior.** O tour das novidades apresenta sete mudanças e correções. Use o direcional ou **LB/RB** para navegar. **X** alterna entre o tour e o resumo ilustrado. No tour, **Y** leva à opção apresentada sem mudar seu valor. Para rever, abra **Sistema → Atualizações → Ver as novidades** e escolha **Tour guiado**.

Em **Sistema → Aparência → Janela e tema → Modo de exibição**, escolha **Janela**, **Maximizado** ou **Tela cheia sem bordas**. A opção vale para o Console Mode e fica salva no perfil. **F11** alterna entre a tela cheia e o modo anterior, sem mudar o monitor ou a resolução do jogo.

Em **Sistema → Feedback e apoio**, você pode relatar um problema, sugerir uma melhoria ou abrir o projeto para deixar uma estrela.

Na primeira abertura de cada perfil, inclusive de quem já usava uma beta, o convite do Ko-fi aparece uma vez, logo após a animação e antes do tour ou das novidades. Use **A** ou **B** para continuar sem abrir o navegador. Se quiser apoiar o projeto, leia o QR Code com o celular ou pressione **X**. Rever o tour ou atualizar o app não repete o convite.

Em **Apoie o projeto**, selecione **Apoiar pelo Ko-fi** para abrir a [página de lippdev](https://ko-fi.com/lippdev) no navegador. A contribuição é opcional.

Escolha um dos 12 problemas comuns, escreva uma descrição ou faça as duas coisas. Quem usa controle pode escolher um problema e continuar com **A**, sem teclado. Em **Outro problema** e nas sugestões, escreva uma mensagem de até 2.000 caracteres. Use **Enter** para mudar de linha e **Tab** para avançar. Se o texto for longo demais para o link, escolha **Copiar texto e continuar** e cole a mensagem no rascunho do GitHub.

A prévia mostra a versão do app, a compilação do Windows quando disponível, a arquitetura e o idioma. **Incluir eventos recentes** começa desligado em cada relato de problema. Ao ligar, o app acrescenta automaticamente até cinco horários e códigos de evento, sem caminhos, links nem nomes de dispositivos.

Revise os dados antes de continuar no GitHub. Você ainda pode editar ou descartar o rascunho. Ao publicar, o relato se torna público. **Sistema → Sobre → Exportar diagnóstico** copia e salva no PC um relatório separado com mais detalhes. Confira o conteúdo antes de compartilhar o arquivo.

## Automação de sessão na 2.0 Beta 4

Com o projetor ligado, escolha a tela de jogo em **Sessão → Telas**. Em **Sistema → TV → Automação**, cole o webhook do Home Assistant em **Ao iniciar a sessão**. Para ligar um projetor por infravermelho, configure o Home Assistant para enviar o comando ao receber esse webhook. O controle de TV por ADB é independente.

Escolha uma espera de **15, 30, 60, 90 ou 120 segundos**. O prazo inclui a detecção da tela e a aplicação da resolução e da frequência escolhidas. Alguns projetores continuam aparecendo no Windows mesmo desligados. Se o driver recusar o modo de vídeo, o Console Mode tenta de novo antes de apagar as outras telas. Cancele com **B** ou **Esc**. A espera extra e as ações vêm desligadas.

Cada ação aceita uma URL HTTP ou HTTPS ou o caminho completo de um arquivo local confiável. O POST envia `{"event":"start"}` ou `{"event":"stop"}`. Scripts `.cmd`, `.bat` e `.ps1` têm 10 segundos para terminar. Um `.exe` pode continuar aberto. Os arquivos recebem o evento em `CONSOLEMODE_EVENT`. Use **Ctrl+V** para colar e **Ctrl+Backspace** para limpar. Salve o campo vazio para desativar. As ações salvas são protegidas pela conta do Windows.

Os botões de teste executam as ações de verdade, sem abrir uma sessão. **Após restaurar o PC** também se aplica ao cancelamento se havia uma ação de início. Se a restauração ficar pendente, o app não dispara a saída nem repete scripts ao reabrir.

**Fechar o iniciador junto** também vale para o Playnite. Ao encerrar a sessão, o Console Mode pede para fechar a janela de tela cheia que abriu. Uma instância que já estava aberta continua funcionando.

Se o Windows não confirmar a restauração das telas, mas ainda houver uma tela principal ativa, confira a disposição dos monitores. O Console Mode guarda o registro como `session-recovery-*.json` ao lado do backup `.ccd` original na pasta de dados. Você pode iniciar outra sessão sem apagar arquivos. A ação de saída é ignorada quando a restauração falha.

**Em preparação para a próxima prévia.** No menu de três pontos de Steam, Playnite ou um app próprio, escolha **Usar como iniciador padrão**. O WakeOn, o atalho 1 Click e `consolemode://start` usam essa escolha. Abrir outro cartão manualmente mantém o padrão. Se remover o app padrão, escolha um novo.

Em **Sessão → Ao encerrar**, ative **Minimizar para a bandeja ao encerrar** para voltar à área de trabalho após uma restauração bem-sucedida. A opção começa desligada. Se também houver falha de áudio, HDR ou VRR, o app mantém o registro de recuperação ativo. Verifique os dispositivos e reabra o Console Mode antes de iniciar outra sessão.

## API de controle local

Desde a Beta 3, a instalação principal (`ConsoleMode.exe`) atende o canal da 1.7.1. A instalação paralela mantém apenas `ConsoleMode2Alpha.Control`. Ao usar uma espera longa, ajuste o tempo limite do cliente para incluir a partida do projetor e a confirmação da imagem. É possível enviar `status` e `stop` por outra conexão enquanto `start` aguarda.

Os links `consolemode://` não dão resposta. Ferramentas que precisam de uma — um agente de controle remoto rodando como serviço do Windows, um plugin de Stream Deck que mostra se o modo console está ligado — podem usar o named pipe `\\.\pipe\ConsoleMode.Control` com o app aberto: envie uma linha JSON e receba outra.

```
→ {"cmd":"status"}          // ou "start", "stop", "show"
← {"ok":true,"active":true,"restoring":false,"mode":"xboxMode","version":"1.5.0"}
```

`start`, `stop` e `show` fazem o mesmo que o link `consolemode://` correspondente e respondem quando o app terminou (`ok:false` com `error` se o modo console não entrou ou a restauração não terminou). `status` só consulta. Só o usuário logado e o LocalSystem conseguem conectar; nada fica exposto na rede.

## Extras opcionais

### HDR

Ativa HDR no monitor de foco enquanto o modo console estiver ligado. Ao sair, o estado anterior é restaurado.

### VRR

O Console Mode pode alterar a opção de VRR do Windows. Para melhor resultado, ligue também VRR / G-SYNC / FreeSync no **painel do driver da GPU** (NVIDIA ou AMD).

### Limite de FPS (RTSS)

Limita a taxa de quadros global durante o modo console (útil em TV 60 Hz). Exige RTSS instalado e em execução. O limite anterior volta ao sair.

## Limitações

- Layouts multi-monitor variam; em alguns setups a restauração pode precisar de uma nova tentativa pela bandeja
- O Modo Xbox não detecta o fim do fullscreen — restaure manualmente
- O limite de FPS é global (limitação do RTSS), não por tela
- O build WinUI 3 precisa ser compilado no Windows (`net8.0-windows`)

## Solução de problemas

### O layout da área de trabalho não foi restaurado

Abra o menu da bandeja e escolha **Restaurar setup**. Se o layout ainda estiver errado, escolha **Restaurar setup** novamente depois que o Windows terminar de aplicar a alteração do monitor. Você também pode reabrir a janela pela bandeja e restaurar manualmente.

### O áudio permaneceu na saída anterior

Confira se a saída de destino está conectada e disponível no Windows antes de iniciar o modo console. Para saídas HDMI/TV, pode ser necessário reconectar o cabo e iniciar o modo novamente.

### O controle aparece mas não faz nada (DualSense / DualShock)

Abra **Sistema → Atalho, ajuda e dados → Testar controle**: ele mostra ao vivo o que o Windows entrega de cada controle. Se a leitura fica vazia enquanto você aperta botões, quase sempre é o Steam capturando o controle (Steam aberto com suporte a PlayStation no Steam Input vira teclado/mouse no desktop). Feche o Steam, ou desligue o suporte a PlayStation no Steam Input, e teste de novo. Se continuar vazio, use **Copiar diagnóstico** e cole no formulário de feedback.

### HDR ou VRR não mudaram

Confirme se o monitor de foco é compatível com o recurso e se o HDR está ativado no Windows. Para VRR, ative também G-SYNC ou FreeSync no painel de controle da GPU quando aplicável.

## Compilar no Windows

Precisa do [Visual Studio 2022](https://visualstudio.microsoft.com/) com a workload **Desenvolvimento de aplicativos da Windows**, ou do SDK do .NET 8 + Windows App SDK.

```powershell
# Baixa o rtss-cli e compila os dois pacotes
.\build\Publish-ConsoleMode.ps1 -Version 1.4.0
```

Saída: `dist\ConsoleMode-Portable-x64.exe` e `dist\ConsoleMode-Setup-x64.exe` (o instalador precisa do [Inno Setup 6](https://jrsoftware.org/isinfo.php): `winget install JRSoftware.InnoSetup`). Abra `ConsoleMode.sln` para depurar.

Para lançar uma versão, faça o merge do PR de release na `main` e rode Actions → **Release** → Run workflow na `main` com a versão (como `1.4.0`, ou `1.4.0-beta.2` para pré-release) e **publish** marcado: o workflow cria a tag e a release no GitHub, gera os dois arquivos e os publica, e o app oferece a atualização. Sem "publish" ele só gera e guarda os arquivos como artefato. Fazer push de uma tag `v*` continua funcionando e faz o mesmo. Com **draft** marcado também, a release é criada como rascunho: só os mantenedores do repositório a veem, o app não oferece nada, nada vai para o winget e a tag ainda não é criada, para dar tempo de experimentar os arquivos; publicar o rascunho no GitHub faz dela uma release normal (e manda uma estável para o winget). **legacy** recebe uma branch (`release/1.7-legacy`) para gerar e anexar na mesma release como `ConsoleModeLegacy-*.exe`: as interfaces do Console Mode 1.6.2, congeladas, que a verificação de atualizações nunca oferece.

A implementação antiga em PowerShell + WPF (1.2 e anteriores) fica na branch [`legacy`](https://github.com/lippdev/consolemode/tree/legacy) e não é usada pelo app WinUI.
