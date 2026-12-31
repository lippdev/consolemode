# Histórico de alterações

Notas em português do Brasil; a versão em inglês (Estados Unidos) fica em `CHANGELOG.en-US.md`. Antes de publicar uma versão, adicione uma seção `## [VERSÃO]` com o changelog daquela versão **nos dois arquivos**. O workflow publica as duas seções correspondentes à tag na mesma release e falha se faltar alguma.

## [Unreleased]

## [2.0.0-beta.5]

- Corrigido um travamento ao abrir o Ko-fi, o formulário de feedback no GitHub ou outros links externos no Windows. Se o navegador não abrir, o convite ou o texto do relato continua disponível.
- Em **Sistema → Aparência → Janela e tema**, escolha **Janela**, **Maximizado** ou **Tela cheia sem bordas**. **F11** alterna a tela cheia. O Console Mode lembra sua escolha e recupera o modo anterior ao sair da tela cheia. Fechar o menu de sessão mantém oculta uma janela que já estava escondida. (#248)
- No primeiro acesso, um tour de nove etapas apresenta o app. Quem atualiza de uma beta anterior da 2.0 recebe um tour de sete etapas com as novidades e correções da Beta 5. Use **X** para alternar entre o tour e o resumo ilustrado e **Y** para abrir a opção apresentada. Para rever, acesse **Sistema → Atualizações → Ver as novidades**.
- Os botões da janela deixam o relógio e as abas livres em janelas pequenas com escala alta.
- Na prévia da 2.0 Beta 5, o aplicativo e o instalador para Windows passam a oferecer japonês, coreano, chinês simplificado e chinês tradicional. Em **Sistema → Idioma**, a troca é imediata. A atualização preserva o idioma do perfil.
- Em **Sistema → Feedback e apoio**, escolha um dos 12 problemas comuns pelo controle ou descreva o que aconteceu no próprio app. Também dá para sugerir uma melhoria, deixar uma estrela no GitHub ou apoiar o projeto pelo [Ko-fi](https://ko-fi.com/lippdev). Se quiser, inclua até cinco eventos recentes no rascunho para revisar no GitHub. O diagnóstico completo continua disponível em **Sistema → Sobre** para exportação local.
- Depois da abertura, antes do tour ou das novidades, cada perfil vê uma única vez o convite opcional para apoiar o projeto no Ko-fi por QR Code ou link. Isso também vale para quem já usava uma beta. O menu de configurações mantém a opção selecionada acima do rodapé ao redimensionar a janela.
- Corrigimos o tratamento de dados inválidos no cache da Steam para evitar falhas ao listar jogos no Início.

- A Beta 5 poderá oferecer a versão estável. O app verifica se o instalador e o SHA-256 pertencem à mesma versão e adia a instalação se uma sessão começar durante o download.
- Perfis inacessíveis ficam protegidos contra gravação. Editar uma opção do jogo preserva os outros valores importados. Corrigimos a redução de logs com acentos e a ocultação de URLs nos diagnósticos.
- A preferência de fundo do Início passou a funcionar. A confirmação da imagem pode ser pedida em toda sessão e só vale para o modo solicitado quando ele estiver ativo e a resposta chegar a tempo. Removemos controles de vibração e escala sem efeito e esclarecemos que a saída de áudio anterior é restaurada.
- O menu do iniciador permite escolher o padrão usado pelo WakeOn, pelo atalho 1 Click e por `consolemode://start`. É possível voltar à bandeja após uma restauração bem-sucedida. Falhas simultâneas de tela e áudio, HDR ou VRR mantêm as etapas pendentes para recuperação. Se o limite de FPS ou a visibilidade dos ícones não voltar, o app preserva o backup e avisa. (#242)

## Prévias anteriores da 2.0

- Na 2.0 Beta 4, uma restauração de telas incompleta deixa de bloquear novas sessões quando há uma tela principal ativa. O backup fica preservado. A espera do projetor inclui novas tentativas de aplicar a resolução e a frequência, e “Fechar o iniciador junto” também vale para o Playnite aberto pela sessão. (#242)

- Na 2.0 Beta 3, Sistema → TV → Automação permite acionar webhooks ou arquivos locais ao iniciar a sessão e após restaurar o PC. O app pode aguardar a tela por até 120 segundos. A instalação principal volta a aceitar comandos locais da 1.7.1, como os do WakeOn. (#242)

- Na 2.0, a saída HDMI da TV pode ser escolhida mesmo com a tela inativa. A lista é atualizada em Sessão e o app aguarda a saída ao ligar a TV. (#240)

- A Beta 1 da 2.0 substitui a 1.7.1 instalada ao aceitar a atualização antecipada e apresenta as novidades na primeira abertura. A atualização da Alpha 2 mantém a instalação separada.

- No menu da sessão, A em Janelas entra nas miniaturas. O direcional escolhe a janela, A alterna para ela, X pede para fechar e B volta à barra.

- A alpha 2.0 estabiliza a fileira ao abrir as opções de um card, abre Licenças no Bloco de Notas e remove os dois atalhos de tour em Sobre. Os sons de navegação tocam somente com o controle.

- A alpha 2.0.0-alpha.1 abre os iniciadores pelo desktop. A integração experimental com a Home do Windows foi adiada. Instalações anteriores podem restaurar a Home em Sistema → Inicialização.

- A alpha 2.0 usa o som de abertura do Console Mode em todos os estilos visuais.

- A tela de boas-vindas da 2.0 mostra os jogos recentes da Steam quando habilitados, um resumo de tela e áudio e um atalho para testar o controle. A fileira de iniciadores não muda.

- Na alpha 2.0, Steam Big Picture, Playnite e apps próprios podem usar a FSE experimental do Windows. Em Sistema → Inicialização, você pode registrar o Console Mode, selecioná-lo como Home e restaurar a Home anterior. A operação em andamento aparece no próprio botão.

- A interface da 2.0 usa Source Sans 3.

- As listas de configuração da 2.0 rolam acima do rodapé e acompanham a seleção pelo controle e teclado.

- Na 2.0, o destaque desliza entre as opções de configuração na direção selecionada.

- Na alpha 2.0 para Windows 11, o Console Mode pode ser registrado como tela inicial do modo Xbox.

- Na 2.0, os controles de minimizar, maximizar, restaurar e fechar ficam integrados ao topo da janela.

## [1.7.0]
### Novidades
- **Uma interface só, com cara de console**: o Console Mode passa a ter apenas a interface Console, que também funciona com mouse e teclado. O Início mostra seus iniciadores numa fileira, com os logos oficiais, sobre a arte dos seus jogos; a fonte é a Inter, o fundo padrão é a Aurora e a barra de título acompanha. Na primeira abertura, um tour guiado passa por tudo e avança sozinho. Quem prefere a interface antiga tem a **Legacy**, no fim desta lista. (#162, #164, #165, #169, #182, #184, #194)
- **Seus aplicativos no Início**: qualquer `.exe` (RetroArch, outro launcher…) vira um bloco pelo **+**, com o ícone e o nome do programa e argumentos opcionais; se ele for só um iniciador que abre o programa de verdade e fecha, a sessão passa a acompanhar esse programa. **☰** (OPTIONS no PlayStation) ou o botão direito do mouse no bloco tira o app do Início. (#161, #185, #198)
- **Perfis por jogo**: cada jogo da Steam lembra a própria resolução, HDR, limite de FPS e saída de áudio, salvos pelo menu da sessão com o jogo rodando. (#170)
- **Menu da sessão fora do modo console**: com o Console Mode aberto (mesmo só na bandeja), o atalho do menu abre o Menu da sessão sem iniciar nenhum launcher ou jogo, para usar o PC do sofá: janelas abertas, volume, tela, áudio, ControlFS, JoyChromium e o mouse pelo controle. Desliga em Sistema → Controle. (#185)
- **Atalho para a visão de tarefas**: um atalho do controle que faz o mesmo que Win + Tab, já ligado com **Select + X**. Com controle Xbox quem move a seleção é o Windows; com controle PlayStation, o Console Mode. (#188)
- **Navegador (JoyChromium)** no menu da sessão, logo abaixo do ControlFS: abre por cima do jogo, usa-se com o controle e se instala por ali mesmo se faltar. (#175, #181)
- **A mesa volta inteira**: os ícones da área de trabalho voltam ao lugar depois da sessão, o ponteiro do mouse sai do caminho quando o iniciador aparece e volta para onde estava, e se o app fechar ou o PC desligar no meio de uma sessão, a próxima abertura restaura telas, áudio e o resto. (#167, #177, #178)
- **Acordar o PC pelo controle**: Sistema → Controle mostra se o adaptador sem fio Xbox, o Bluetooth ou o controle no cabo podem acordar o PC da suspensão e, em **Ativar**, liga isso para eles. Junto com **Entrar ao conectar um controle**, o botão central acorda o PC direto no modo console. (#168)
- **Abertura e sons**: ao abrir, o logo do Console Mode "liga" com um som de entrada (de vez em quando, de surpresa, vem uma abertura inspirada no Xbox 360 ou no PS4); mover, confirmar, voltar e trocar de aba têm sons novos. Sistema → App escolhe o estilo e desliga a abertura ou os sons. (#183, #184)
- **Escala de console**: a interface e o Menu da sessão ocupam sempre a mesma proporção da tela, com o Windows em 100 %, 150 % ou 200 % e em 1080p, 1440p ou 4K. (#185)
- Avisos na tela de jogo entram deslizando pela direita, mostram quanto tempo falta e saem pelo mesmo lado; as listas de opções esmaecem nas bordas quando há mais itens e mostram onde você está. (#185)
- Bateria do controle no menu da sessão e na barra de cima, e um relatório de diagnóstico para copiar em Sistema. (#159, #160)
- O aviso de atualização mostra o destaque da versão no idioma do app, quando há changelog nele. (#158)
- **Console Mode Legacy**, para quem prefere a interface antiga: na mesma release, `ConsoleModeLegacy-Setup-x64.exe` e `ConsoleModeLegacy-Portable-x64.exe` são o Console Mode 1.6.2 como era, com as interfaces Desktop e Console e o controle da TV. Abre com os ajustes que você já tem e guarda os que só esta versão usa, então dá para ir e voltar sem perder nada. Está congelada: sem novas funções, sem correções, e nunca oferece atualização. Para voltar, instale a versão atual por cima. (#200, #202)
### Mudanças
- Início: clicar num iniciador (ou apertar A nele) só escolhe o que vai abrir; quem começa é **Jogar agora**. (#193)
- A interface Desktop sai do app: tudo o que ela fazia está na aba Sistema. Ela continua na **Legacy**. (#184)
- Controle da TV (Google TV / Android TV pela rede) fica fora da 1.7: a categoria **TV** some da aba Sistema e a sessão não liga mais a TV nem a coloca em espera. Os ajustes de quem já configurou ficam guardados, e na **Legacy** ele continua funcionando. (#195)
### Correções
- Playnite: abrir um jogo não encerra mais a sessão quando o Playnite esconde a própria janela ("Minimizar após iniciar o jogo", que o tema Selene liga). (#191)
- Telas: quando o Windows troca o nome das telas no meio da sessão, a resolução escolhida vai para a TV e a volta ao PC liga e desliga as telas certas. (#191)
- Sistema e Sessão: depois de escolher uma opção numa lista, ou de fechá-la com B, o foco fica na mesma linha. (#196)
- Saída de áudio **A que aparecer ao conectar**: funciona também quando a saída da TV já estava ligada antes da sessão. (#180)
- Controles: um analógico que aparece fora do centro desde o início não deixa mais o menu "subindo sozinho". (#180)
- Ajustes: o `config.json` guarda de volta os ajustes que esta versão não conhece em vez de descartá-los ao salvar; é o que deixa trocar entre esta versão e a Legacy sem perder nada dos dois lados. (#201)

## [1.7.0-beta.4]
### Novidades
- Início: os aplicativos que você adicionou pelo **+** saem da Início pelo próprio bloco. Com o foco nele, **☰** (OPTIONS no PlayStation) ou o botão direito do mouse abre um menu com **Remover da Início**. Antes só dava para tirar pela aba Sistema. Steam, Playnite e modo Xbox não têm esse menu, e no resto da Início o **☰** continua começando a jogar. (#198)

## [1.7.0-beta.3]
### Mudanças
- Início: clicar num iniciador (ou apertar A nele) só escolhe o que vai abrir; quem começa é **Jogar agora**. Antes o clique já entrava no modo console, e escolher parecia abrir sozinho. No controle e no teclado, o foco desce para **Jogar agora** depois da escolha, então um segundo A joga. (#193)
- Tour guiado: cada parada avança sozinha depois do tempo de ler o texto (de 7 a 16 s), com uma barra embaixo do cartão mostrando quanto falta, e a última fecha o tour. Ninguém fica preso numa parada se o controle não responder (houve relato com controle de PS5). **A** avança na hora e **B** pula, como antes. (#194)
- Controle da TV (Google TV / Android TV pela rede) sai da 1.7: a categoria **TV** some da aba Sistema e a sessão não liga mais a TV nem a coloca em espera na volta. Os ajustes de quem já configurou ficam guardados para quando ele voltar. (#195)
### Correções
- Sistema e Sessão: escolher uma opção numa lista (resolução, saída de áudio, como desligar as outras telas...) ou fechá-la com B deixa o foco na mesma linha. Antes ele voltava para a categoria ou para a primeira tela, e era preciso descer tudo de novo. (#196)

## [1.7.0-beta.2]
### Correções
- Playnite: abrir um jogo não encerra mais a sessão. Com "Minimizar após iniciar o jogo" ligado (o tema Selene liga), o Playnite esconde a janela enquanto o jogo roda, e depois de 20 s o Console Mode achava que ele tinha fechado e devolvia as telas da mesa no meio do jogo. Agora a sessão segue até o Playnite fechar de verdade. (#191)
- Telas: quando o Windows troca o nome das telas no meio da sessão (a TV entra como `DISPLAY3` e sai como `DISPLAY1`), a resolução escolhida vai para a TV e a volta ao PC liga e desliga as telas certas; antes, ele podia desligar um monitor da mesa achando que era a TV. A volta também não perde mais 10 s tentando desligar a TV enquanto ela ainda é a tela principal. (#191)

## [1.7.0-beta.1]
### Novidades
- **Atalho para a visão de tarefas**: um atalho do controle que faz o mesmo que Win + Tab, abrindo a visão de tarefas do Windows com todas as janelas, numa sessão ou fora dela. Com ela aberta, o direcional ou o analógico escolhe a janela, A abre e B fecha: com controle Xbox quem faz isso é o próprio Windows, e com controle PlayStation é o Console Mode (opção **Navegar na visão de tarefas com controle PlayStation**, ligada por padrão). Já vem ligado com **Select + X** (troque ou desligue em Sistema → Controle; o botão Xbox sozinho, segurado, também serve). Nas três primeiras vezes, um aviso desliza no canto mostrando os botões e a visão abre logo depois, já que nada aparece por cima dela. (#188)
### Correções
- Tour guiado: os botões **Pular tutorial** e **Voltar** não cortam mais a parte de baixo das letras e ficam da mesma altura que **Próximo**. (#187)

## [1.7.0-alpha.3]
### Novidades
- **Uma interface só, com tour guiado**: o Console Mode passa a ter apenas a interface Console, que também funciona com mouse e teclado (clique nas abas, Page Up / Page Down, Enter e Esc). A interface Desktop e a opção Interface saíram; o que só existia nela foi para a aba Sistema: o contador de FPS (estilo, tamanho, posição, cor e itens), os argumentos e o processo a acompanhar do aplicativo personalizado, o relatório de diagnóstico e a versão do app. Embaixo da lista, a aba Sistema mostra o que faz o ajuste em foco. Na aba Sessão, as telas voltam a aparecer como nas configurações de vídeo do Windows: cada uma onde fica na mesa e na proporção real (um monitor em pé aparece em pé), e as desligadas tracejadas. Na primeira vez que você abre, um tour destaca as abas, os iniciadores, o botão de jogar, as telas, os ajustes rápidos, as configurações e os atalhos do controle (A avança, B pula); para ver de novo, Sistema → App → Tutorial. (#184)
- Os ícones da área de trabalho voltam ao lugar depois da sessão: trocar a tela principal podia fazer o Windows embaralhá-los. O Console Mode salva a posição antes de mexer nas telas e os recoloca alguns segundos depois de restaurar a mesa. Liga e desliga em Ajustes → **Devolver os ícones da área de trabalho ao lugar** (ligado por padrão); não faz nada com **Organizar ícones automaticamente** ligado. (#167)
- **Acordar o PC pelo controle**: em Ajustes (e na aba Sistema → Controle do modo Console), o Console Mode mostra se o adaptador sem fio Xbox, o Bluetooth ou o controle no cabo podem acordar o PC da suspensão e, em **Ativar**, liga isso para eles (o Windows pede permissão de administrador). Junto com **Entrar ao conectar um controle**, apertar o botão central do controle acorda o PC direto no modo console. Não funciona com o PC desligado ou em hibernação. (#168)
- Interface Console: os blocos do Início mostram os logos oficiais da Steam, do Playnite e do Xbox, lidos dos apps instalados, e o Aplicativo personalizado mostra o ícone do seu `.exe`. Sem o app instalado, o bloco mantém o ícone genérico. (#169)
- **Perfis por jogo**: cada jogo da Steam pode ter sua própria resolução, HDR, limite de FPS e saída de áudio. Com o jogo rodando, abra o menu da sessão e escolha **Perfil do jogo → Salvar os ajustes atuais**; da próxima vez que ele abrir no modo console, o perfil é aplicado sozinho e desfeito quando o jogo fecha. Vale também para jogos da Steam abertos pelo Playnite ou pelo app Xbox. Os perfis ficam em Ajustes → **Perfis por jogo**, onde dá para apagá-los. (#170)
- **Navegador (JoyChromium)** no menu da sessão, fixo logo abaixo do ControlFS e funcionando do mesmo jeito: o [JoyChromium](https://github.com/lippdev/joychromium) (o navegador para a TV que se usa com o controle) abre em tela cheia por cima do jogo e, se não estiver instalado, o primeiro clique baixa a versão mais recente, confere o SHA-256 e instala. Voltar ao PC com ele aberto o tira da tela cheia e o deixa como janela, sem perder as abas. (#175, #181)
- **Tirar o ponteiro do mouse do caminho** (issue #172): quando o iniciador aparece na TV, o ponteiro vai para o canto inferior direito da tela de jogo (duas vezes, porque a Steam o recentraliza ao abrir) e, ao voltar ao PC, volta para onde estava. Ligado por padrão; desligue em Ajustes ou em Sistema → Ao entrar no modo console. Baseado na versão de @JarJarShinks no #173. (#177)
- Barra de título redesenhada: na interface Console, o fundo vai até a borda de cima da janela (sem a faixa cinza) e os botões de minimizar, maximizar e fechar ficam brancos, com o mesmo realce suave dos botões da interface; na interface Desktop, o ícone e o nome ficam maiores e os botões ocupam a altura toda da barra. (#182)
- Interface Console: sons novos. Mover, confirmar e voltar usam sons de vidro e de "minimizar" do pacote Interface Sounds da Kenney (CC0), e trocar de aba (LB / RB) ganhou um som próprio, um tique de cristal gerado pelo script de sons do tema Selene (MIT). Os sons tocam só com o controle (e o teclado): clicar com o mouse, na interface Console ou no menu da sessão, não faz mais som. (#183)
- **Abertura**: ao abrir, o logo do Console Mode "liga" no escuro: a luz de energia da base acende e pulsa, a tela se desenha e acende verde, o >_ é digitado com o cursor piscando e o nome aparece, com um som de entrada, enquanto o app carrega (uns 3 s); depois passa para a interface com um fade. Qualquer botão, clique ou tecla pula. A abertura oficial é a do Console Mode, mas de vez em quando (cerca de 1 em cada 8) o app abre de surpresa com uma inspirada no Xbox 360 (faixas verdes girando até um orbe de luz) ou no PS4 (ondas de luz sobre o azul), cada uma com o som de inicialização do console. Em Sistema → App dá para escolher o **estilo da abertura** (escolher qualquer um, até o do Console Mode, fixa o estilo e acaba com as surpresas), ver a abertura na hora, escolher **Nenhuma** para o app abrir direto, sem abertura, ou desligar só o som. Não aparece quando o app inicia escondido (com o Windows ou pela bandeja). (#184)
- Avisos na tela de jogo (como abrir o menu da sessão, bateria fraca): entram deslizando da borda direita da tela, ficam com uma barrinha que mostra quanto tempo falta e saem deslizando pelo mesmo lado; o tamanho acompanha a tela, como o resto da interface. (#185)
- **Menu da sessão fora do modo console**: com o Console Mode aberto (mesmo só na bandeja), o atalho do menu abre o Menu da sessão sem iniciar nenhum launcher ou jogo, para usar o PC do sofá: janelas abertas, volume, tela, áudio, HDR, ControlFS, JoyChromium e, agora também fora da sessão, esconder o cursor e controlar o mouse com o controle. Deixou de ser uma prévia; desliga em Sistema → Controle → **Menu da sessão fora do modo console** (ligado por padrão). (#185)
- Escala de console: a interface e o Menu da sessão são desenhados para uma tela de 1080 de altura e ocupam sempre a mesma proporção da tela, como num console. Com o Windows em 125 %, 150 % ou 200 %, ou numa TV 4K, ficam com a mesma cara que num monitor 1080p em 100 %, sem nada grande demais ou cortado. (#185)
- Início: os ícones dos apps nos tiles (Steam, Playnite, Xbox, apps personalizados) não ficam mais serrilhados; o Console Mode reduz cada ícone ao tamanho exato da tela, com bordas suaves, inclusive em telas com escala de 125 % ou 150 % e no tile com foco. (#185)
- Sistema e menu da sessão: a lista de opções esmaece no fundo nas bordas de cima e de baixo quando há mais itens para aquele lado, em vez de terminar cortada, e uma barra fina à direita mostra onde você está na lista quando ela é maior que a tela. Ao abrir a aba ou trocar de categoria, a borda já aparece esmaecida, sem mostrar o corte antes. (#185)
- Sistema → Outros apps do desenvolvedor agora mostra o ControlFS (alpha), o Tako Launcher (alpha fechado) e o JoyChromium (beta) em cards, como os jogos de um console: a arte do app em cima, o nome, a fase e uma linha sobre o que é; o WakeOn e o Next Boost saíram da lista. (#185)
- **Vários aplicativos personalizados**: cada `.exe` que você adicionar vira um bloco no Início, com o ícone e o nome do programa; o bloco **+ Adicionar app** no fim da fileira (ou Sistema → Ao entrar no modo console → Adicionar aplicativo personalizado) escolhe o arquivo. Em Sistema dá para trocar o `.exe`, os argumentos e o processo a acompanhar do app selecionado, ou removê-lo. O app personalizado que você já tinha vira o primeiro da lista. (#185)
- Aplicativo personalizado: quando o `.exe` aberto é só um iniciador que abre o programa de verdade e fecha (comum em emuladores e lançadores), o Console Mode passa a acompanhar sozinho o programa que ele abriu, leva a janela dele para a tela de jogo e encerra a sessão quando ele fecha. Não é mais preciso preencher **Processo a acompanhar** nesses casos; quem preencher continua mandando. (#185)
### Correções
- Aplicativo personalizado: o Console Mode leva para a tela de jogo só a maior janela do programa, em vez de todas as que o Windows aponta como principal; uma dica de ferramenta não é mais esticada sobre a TV. (#175)
- Se o app fechar ou o PC desligar no meio de uma sessão, a próxima abertura do Console Mode restaura tudo o que a sessão mudou (telas, áudio, RTSS, ícones da área de trabalho e ponteiro) e avisa. Antes, as telas ficavam como a sessão deixou até você arrumar à mão. (#178)
- Saída de áudio **A que aparecer ao conectar**: quando a saída da própria TV já estava ligada antes da sessão (e por isso nunca "aparecia"), o áudio ficava na mesa; agora, se nenhuma saída nova surgir em uns 10 s, o Console Mode usa a saída da tela de jogo que já estava ativa. Uma soundbar ou receiver que acorde depois continua tendo prioridade. (issue #149, #180)
- Controles: um analógico que aparece fora do centro desde o início (um eixo que não é analógico de verdade, ou uma leitura errada) não deixa mais o menu "subindo sozinho". O analógico só passa a valer depois de ser visto no centro; o direcional e os botões continuam funcionando. (issue #149, #180)
- Interface Console, aba Sessão: as legendas dos ajustes rápidos quebram em duas linhas em vez de serem cortadas com reticências ("Resolución y frecuencia…" em espanhol, por exemplo). (#180)

## [1.7.0-alpha.2]
### Novidades
- Interface Console: plano de fundo novo por padrão, a **Aurora**, com brilhos suaves verde e azul e linhas finas em arco sobre um azul bem escuro. As capas da Steam continuam disponíveis em Sistema → Plano de fundo → Capas da Steam (quem usava o fundo padrão passa a ver a Aurora). (#165)

### Correções
- Configurações do modo Console: a lista de opções da aba Sistema não passa mais da borda direita da tela e começa logo ao lado das categorias, e o fundo escurece nessa aba para as linhas ficarem legíveis sobre qualquer capa ou imagem. Clicar com o mouse numa categoria agora sempre a abre; antes, depois de entrar nas opções, o clique voltava para a categoria anterior. (#165)
- Configurações do modo Console: botões das categorias e opções sem o cinza e o texto apagado do estilo padrão; passar o mouse e clicar agora têm transição suave, e a categoria escolhida acende com animação. (#165)

## [1.7.0-alpha.1]
### Novidades
- Interface Console com cara de console de mesa: o Início mostra os iniciadores numa fileira no topo, sobre a arte dos seus jogos (Jogar agora em formato de pílula logo abaixo, com a tela, o áudio, a resolução e o HDR numa linha só), as abas ficam à esquerda e a aba Sistema virou uma lista de categorias à esquerda com só as opções daquela categoria à direita. Blocos sem borda fina, cantos mais arredondados e menos repetição: o resumo do setup saiu do Início (está na Sessão). (#162)
- Interface Console: fonte nova, a Inter (embutida no app), com o título e o Jogar agora em negrito, mais legível de longe na TV. No Início, andar pela fileira de iniciadores já escolhe o que abre, como no PS5: o escolhido ganha um selo ✓ e uma barra verde, os outros ficam mais apagados, e A no bloco abre direto. (#164)
- Modo **Aplicativo personalizado**: em Ajustes → Ao entrar no modo console, escolha qualquer `.exe` (RetroArch, outro launcher…) com argumentos opcionais. O Console Mode prepara a TV, abre o app na tela de jogo e restaura a mesa sozinho quando ele fecha. Para launchers que só abrem outro programa e fecham, informe em **Processo a acompanhar** o nome do processo do programa de verdade. Se ele nunca aparecer, a sessão continua até você encerrá-la (segurar Start + Select). (#161)
- Bateria do controle: o cabeçalho do menu da sessão e a barra de cima da interface Console (ao lado do relógio) mostram o nível da bateria do controle, com o ícone de carregando quando ele está no cabo. Funciona com controles Xbox sem fio, DualSense e DualShock 4 (por USB e Bluetooth); quando o Windows só dá um nível aproximado, o número vem com "~". Com vários controles, aparece o mais descarregado, e controles com fio sem bateria não mostram nada. Durante a sessão, um aviso no canto da TV avisa quando a bateria chega a 15 % e de novo a 5 %, sem repetir. (#160)
- Diagnóstico em Ajustes: um card novo mostra, só para leitura, a versão e o canal do app, o Windows, as telas (resolução, HDR, qual é a de jogo e quais são ocultadas), as saídas de áudio, os controles conectados, se Steam, Playnite, RTSS e ControlFS foram encontrados e o fim do log. **Copiar relatório** copia tudo em texto para colar numa issue, sem o seu nome de usuário nos caminhos e sem chaves. (#159)
- Aviso de atualização em português: o destaque da nova versão aparece no idioma do app quando há um changelog nele (hoje, português); os outros idiomas continuam vendo o destaque em inglês. Vale a partir das atualizações publicadas depois desta versão. (#158)

## [1.6.2]
### Novidades
- Minimizar para a bandeja: com a nova opção em Ajustes (também na interface Console, em Sistema), minimizar a janela tira o Console Mode da barra de tarefas e deixa só o ícone nos ícones ocultos; um clique no ícone abre de novo. Vem desligada. (#150)
- Interface em alemão (Deutsch), traduzida por [u/Skinner99](https://www.reddit.com/user/Skinner99/) no Reddit, e em francês (Français) e russo (Русский). Quem usa o Windows num desses idiomas já abre o app nele, e o instalador também oferece as opções. (#151)

## [1.6.1]
### Novidades
- Tour guiado do menu da sessão: na primeira vez que o menu abre, ele oferece um tour opcional que destaca cada opção e explica o que ela faz, incluindo a diferença entre **Voltar ao PC** (restaura a mesa e o app fica na bandeja) e **Sair do Console Mode** (restaura e fecha o app). Para ver de novo, aperte Y (△) ou F1 no menu, ou use Ajustes → Tour do menu da sessão. (#144)
- Contador de FPS repaginado: os números ficam num card escuro e arredondado (dá para desligar) em três tamanhos, Pequeno, Médio e Grande. Dá para escolher o canto da tela onde ele aparece (ou deixar a posição do RTSS) e ajustar tudo pelo próprio menu da sessão: A em "Contador de FPS" abre a lista com estilo, tamanho, posição, fundo, cor e, no Personalizado, os itens. Novos estilos: Apenas FPS, Compacto (FPS e uso de CPU, GPU e RAM numa linha) e Detalhado (FPS, tempo de quadro e API, mais clock da CPU, clock e temperatura da GPU, VRAM e RAM). No Personalizado, os itens do PC também podem ser escolhidos um a um. Os dados vêm do Windows e do driver de vídeo, sem instalar nada; quem já usava "Compacto" continua vendo só o FPS. (#146)
- Cursor do mouse fora do caminho: a linha "Ocultar o cursor do mouse" do menu da sessão esconde o cursor (útil em emuladores que deixam o cursor no meio da TV) até você desligá-la ou voltar ao PC; nada acontece sozinho. E, para jogos e emuladores cujos menus não aceitam o controle, a linha "Controlar o mouse com o controle" do menu da sessão faz o analógico esquerdo mover o cursor, o direito rolar, A clicar, A duas vezes clicar com o botão direito e A segurado arrastar. Vale até o fim da sessão. (#145)

### Mudanças
- O menu da sessão não mostra mais a linha "Gravar os últimos 30 s · em breve", que nunca funcionou. (#147)

### Atualizando da 1.6.0
- O app mostra o aviso: clique em **Atualizar agora**. As configurações são mantidas; quem usava o contador "Compacto" continua vendo só o FPS (agora com o nome "Apenas FPS").

## [1.6.0]
### Novidades
- Interface Console redesenhada, com cara de console: barra no topo com três abas (Início, Sessão e Sistema) que você troca com LB/RB (L1/R1 no PlayStation), blocos das telas que mostram o que vai acontecer com cada monitor, ajustes rápidos com ícones e foco que cresce ao passar. Início traz o banner com Jogar agora e um resumo do setup atual (tela de jogo, áudio, iniciador e HDR/VRR). (#117)
- Menu da sessão redesenhado como o overlay do Steam (Shift+Tab): cobre a tela inteira, o jogo escurece e desfoca por trás, um painel lateral reúne as opções (volume com medidor, resolução, áudio, FPS, HDR) e no meio ficam as **janelas abertas**, um Alt+Tab interno: o direcional escolhe, A traz a janela para a frente, X a fecha (com confirmação) e B volta ao jogo. Os cartões mostram o ícone de cada programa. Fora da sessão ele abre como prévia. (#120, #127, #133, #135)
- Explorador de arquivos no menu da sessão: a linha "Explorador de arquivos (ControlFS)" abre o ControlFS, o gerenciador de arquivos de código aberto da equipe, feito para o controle, em tela cheia na tela da sessão. Se ele não estiver instalado, A baixa e instala ali mesmo, com o instalador conferido (SHA-256) antes de rodar. (#122, #136, #137)
- Contador de FPS sobre o jogo, pelo RivaTuner (RTSS): escolha em Ajustes ou alterne com A na linha "Contador de FPS" do menu da sessão. Estilos: Afterburner (padrão; não mexe em nada), Desligado, Compacto (só o FPS), Detalhado (API, FPS e tempo de quadro) e Personalizado, em que você escolhe os itens, se ficam numa linha só e a cor dos números. Fora de "Afterburner", o OSD do MSI Afterburner fica escondido durante a sessão e volta sozinho ao voltar ao PC. (#138, #139)
- Atalhos do controle à sua escolha: o botão que abre o Console Mode, o do menu da sessão e o de voltar ao PC são configuráveis em Ajustes (segure os botões que você quer e solte). Nenhum vem ligado: na primeira abertura o app mostra a configuração, com uma sugestão para cada ação (Home, Select + Y e Start + Select). Um mesmo botão não pode servir para duas ações. (#116)
- Ajustes → TV: o modo console liga a Google TV / Android TV pela rede e troca para a entrada HDMI do PC; também pode colocá-la em espera ao voltar ao PC. (#126)
- Plano de fundo da interface Console: por padrão, uma colagem com as capas dos seus jogos instalados na Steam sob um gradiente escuro (o app só lê as imagens que a Steam já baixou). Dá para trocar por só o gradiente ou por uma imagem sua, em Sistema → Plano de fundo. (#117)
- Sons na interface Console ao mover o foco, escolher e voltar, criados pelo próprio app. Dá para desligar em Ajustes → Sons da interface. (#117)
- Interface Console: a aba Sistema dá acesso aos ajustes do modo PC (Playnite, TV, contador de FPS, Steam, tutorial e pasta de dados), com as opções de controle agrupadas, a escolha do layout dos botões (Automático, Xbox ou PlayStation) com prévia e um editor de atalhos com cartões e botões maiores. (#128, #131)

### Mudanças
- Telas e áudio agora são controlados pelas APIs do próprio Windows. O app não embute mais o MultiMonitorTool nem o SoundVolumeView, da NirSoft: o pacote fica só com código do projeto e o rtss-cli (MIT), o que abre caminho para assinar o executável e reduz alertas falsos de antivírus. As telas salvas, a saída de áudio escolhida e o backup da mesa continuam valendo. (#91, #97, #98, #99, #110, #119)
- Steam: ao voltar ao PC, o Big Picture é fechado e a janela da Steam vai para a bandeja, com o cliente ainda em execução. O pedido só vai para janelas da própria Steam, então jogos e outras janelas não são tocados, e nada acontece se houver um jogo rodando. Dá para desligar em Ajustes → "Mandar a Steam para a bandeja ao voltar ao PC". (#121, #131, #140)
- Publicar uma versão estável também abre o PR de atualização no winget (`winget install lippdev.ConsoleMode`). (#106)

### Correções
- Telas: ao voltar para o PC o layout volta idêntico ao de antes (a tela 2 não desliza mais para o lado) e a TV continua desligada. O resultado é conferido com o backup e refeito se preciso. (#134)
- Telas: um monitor girado (em retrato) volta em retrato ao restaurar a mesa; antes a rotação não era salva. (#108)
- Telas: a tela principal vem da flag do próprio Windows, então com telas clonadas não há mais ambiguidade. (#110)
- Playnite: quando ele demora para abrir, o app não volta mais para o PC depois de alguns segundos; só restaura a mesa quando o Playnite fecha de verdade. (#83)
- Áudio: se a troca da saída falhar, a sessão continua em vez de ser desfeita depois de as telas já terem sido trocadas. (#109)
- Controles: o DualSense (PS5) por Bluetooth e o DualShock são lidos direto por HID nos atalhos, na interface Console e no menu da sessão. (#130, #132)
- Controles: um controle que manda leituras impossíveis (muitos botões apertados ao mesmo tempo, direcional preso) é ignorado. (#115)
- Interface Console: navegar pelo controle não trava mais; "para cima" e "para baixo" funcionam entre colunas e, ao trocar de aba, o foco cai no primeiro item dela. (#117)
- Menu da sessão: o aviso que mostra o atalho no início da sessão não fica mais preso na tela. (#114)

### Atualizando da 1.5.1
- O app mostra o aviso: clique em **Atualizar agora**. As configurações, as telas salvas e a saída de áudio são mantidas.
- Os atalhos do controle precisam ser escolhidos de novo: quem usava o botão Home ou Start + Select confirma (ou troca) na configuração que o app mostra na primeira abertura.
- Os arquivos antigos do MultiMonitorTool e do SoundVolumeView ficam na pasta `tools` até você apagá-los à mão; o app não os usa mais.

## [1.6.0-beta.8]
### Atenção: versão beta, não é a estável
- Esta é uma versão de teste da 1.6. A versão estável continua sendo a 1.5.1, e quem está nela não recebe esta atualização automaticamente: só quem ligou Ajustes → "Receber versões de teste (alpha e beta)" ou já está numa alpha/beta. Se algo falhar, volte para a 1.5.1 e conte pelo botão de feedback (anexe o `consolemode.log`).

### Correções
- Contador de FPS: o estilo salvo em Ajustes agora vale assim que a sessão começa. Antes, o contador só aparecia depois de alternar a linha "Contador de FPS" no menu da sessão. (#139)
- Voltar ao PC: o pedido de fechar o Big Picture só vai para janelas da própria Steam. Antes, um jogo em tela cheia (os feitos com SDL, como os da Valve e muitos indies) podia receber o pedido e fechar. (#140)

## [1.6.0-beta.7]
### Atenção: versão beta, não é a estável
- Esta é uma versão de teste da 1.6. A versão estável continua sendo a 1.5.1, e quem está nela não recebe esta atualização automaticamente: só quem ligou Ajustes → "Receber versões de teste (alpha e beta)" ou já está numa alpha/beta. Se algo falhar, volte para a 1.5.1 e conte pelo botão de feedback (anexe o `consolemode.log`).

### Novidades
- Contador de FPS sobre o jogo, pelo RivaTuner (RTSS), no estilo do Console Mode: escolha em Ajustes ou alterne com A na nova linha "Contador de FPS" do menu da sessão. Estilos: Afterburner (padrão; não mexe em nada), Desligado (nada na tela), Compacto (só o FPS), Detalhado (API, FPS e tempo de quadro) e Personalizado, em que você escolhe os itens, se ficam numa linha só e a cor dos números. Fora de "Afterburner", o OSD do MSI Afterburner fica escondido durante a sessão e volta sozinho ao voltar ao PC; a configuração do Afterburner não é alterada. (#138)

## [1.6.0-beta.6]
### Atenção: versão beta, não é a estável
- Esta é uma versão de teste da 1.6. A versão estável continua sendo a 1.5.1, e quem está nela não recebe esta atualização automaticamente: só quem ligou Ajustes → "Receber versões de teste (alpha e beta)" ou já está numa alpha/beta. Se algo falhar, volte para a 1.5.1 e conte pelo botão de feedback (anexe o `consolemode.log`).

### Correções
- Menu da sessão: depois de instalar o ControlFS pela linha "Explorador de arquivos", o menu continua na frente e a linha diz "Instalado · aperte para abrir"; o ControlFS abre no próximo A. Antes ele abria sozinho atrás do jogo e o menu sumia. (#137)

## [1.6.0-beta.5]
### Atenção: versão beta, não é a estável
- Esta é uma versão de teste da 1.6. A versão estável continua sendo a 1.5.1, e quem está nela não recebe esta atualização automaticamente: só quem ligou Ajustes → "Receber versões de teste (alpha e beta)" ou já está numa alpha/beta. Se algo falhar, volte para a 1.5.1 e conte pelo botão de feedback (anexe o `consolemode.log`).

### Novidades
- Menu da sessão: sem o ControlFS instalado, apertar A em "Explorador de arquivos (ControlFS)" agora baixa e instala o ControlFS ali mesmo, sem sair do controle: a linha mostra o progresso, o instalador é conferido (SHA-256) antes de rodar e, ao terminar, o ControlFS abre em tela cheia. Se não der (sem internet, por exemplo), a linha avisa e o próximo A abre a página de download. (#136)

## [1.6.0-beta.4]
### Atenção: versão beta, não é a estável
- Esta é uma versão de teste da 1.6. A versão estável continua sendo a 1.5.1, e quem está nela não recebe esta atualização automaticamente: só quem ligou Ajustes → "Receber versões de teste (alpha e beta)" ou já está numa alpha/beta. Se algo falhar, volte para a 1.5.1 e conte pelo botão de feedback (anexe o `consolemode.log`).

### Correções
- Menu da sessão: os cartões das janelas têm todos o mesmo tamanho e mostram o ícone certo de cada programa (também de apps da Microsoft Store), nítido na TV; a confirmação de fechar janela ganhou um cartão próprio com o ícone e o título da janela, "Cancelar" e "Fechar janela" em destaque. (#135)

## [1.6.0-beta.3]
### Atenção: versão beta, não é a estável
- Esta é uma versão de teste da 1.6. A versão estável continua sendo a 1.5.1, e quem está nela não recebe esta atualização automaticamente: só quem ligou Ajustes → "Receber versões de teste (alpha e beta)" ou já está numa alpha/beta. Se algo falhar, volte para a 1.5.1 e conte pelo botão de feedback (anexe o `consolemode.log`).

### Correções
- Voltar do Big Picture agora fecha apenas a janela da Steam para a bandeja, mantendo o cliente em execução; jogos e outras janelas são preservados. (#131)
- Ajustes da interface Console: opções de controle agrupadas, escolha persistente do layout Automático/Xbox/PlayStation com prévia e editor de atalhos com cartões e botões maiores. (#131)

## [1.6.0-beta.2]
### Atenção: versão beta, não é a estável
- Esta é uma versão de teste da 1.6. A versão estável continua sendo a 1.5.1, e quem está nela não recebe esta atualização automaticamente: só quem ligou Ajustes → "Receber versões de teste (alpha e beta)" ou já está numa alpha/beta. Se algo falhar, volte para a 1.5.1 e conte pelo botão de feedback (anexe o `consolemode.log`).

### Correções
- Menu da sessão: ← e → percorrem os cartões das janelas abertas pela posição, sem falhar; no último cartão da linha nada se move. (#133)
- Controles: o DualSense (PS5) por Bluetooth voltou a ser lido pelas teclas de atalho e pelo menu da sessão; o log registra o formato do primeiro relatório de cada controle Sony. (#132)

## [1.6.0-beta.1]
### Atenção: versão beta, não é a estável
- Esta é uma versão de teste da 1.6. A versão estável continua sendo a 1.5.1, e quem está nela não recebe esta atualização automaticamente: só quem ligou Ajustes → "Receber versões de teste (alpha e beta)" ou já está numa alpha. Se algo falhar, volte para a 1.5.1 e conte pelo botão de feedback (anexe o `consolemode.log`).

### Correções
- Telas: ao voltar para o PC o layout volta idêntico ao de antes (a tela 2 não desliza mais para o lado) e a TV continua desligada. Só voltam as telas que estavam ligadas, a TV é desconectada antes das posições, o resultado é conferido com o backup e refeito se preciso. (#134)

## [1.6.0-alpha.5]

### Correções
- Tela Console: leitura direta do DualShock por HID; overlay: navegação da lateral para as janelas, remoção do X dos cartões e logo do ControlFS. (#130)


## [1.6.0-alpha.4]
### Novidades
- Ajustes → TV: o modo console liga a Google TV / Android TV pela rede e troca para a entrada HDMI do PC; também pode colocá-la em espera ao restaurar. (#126)

### Correções
- Interface Console: a aba Sistema agora permite configurar atalhos personalizados e acessar os ajustes do modo PC, incluindo Playnite, Android TV, FPS personalizado, fechar a Steam, tutorial e pasta de dados. (#128)
- Menu da sessão: fechar uma janela pelo Alt+Tab interno agora pede confirmação; Cancelar mantém a janela aberta e devolve o foco ao cartão. (#127)

## [1.6.0-alpha.3]
### Novidades
- Menu da sessão: painel fixo no topo da lateral com o **Explorador de arquivos (ControlFS)**, o gerenciador de arquivos de código aberto da equipe, feito para o controle. Um toque abre o ControlFS por cima, sempre em tela cheia na tela da sessão (ou o traz para a frente se já estiver aberto); se não estiver instalado, abre a página de download. O Console Mode só o chama pelo `--start` dele, não o encerra nem envia F11 a outra janela se o Windows negar o foco. (#122)
- Menu da sessão (o atalho do controle, Select + Y na sugestão) redesenhado como o overlay do Steam (Shift+Tab): cobre a tela inteira, o jogo escurece e desfoca por trás, um painel lateral reúne as opções (volume com medidor, resolução, áudio, FPS, HDR) e no meio ficam sempre visíveis as **janelas abertas**, um ALT+TAB interno: o direcional escolhe, A traz a janela para a frente, X a fecha e B volta ao jogo (trocar de janela não encerra a sessão). O vidro fosco só aparece se os efeitos de transparência do Windows estiverem ligados (senão o painel fica escuro e sólido, e muda ao vivo se você trocar a configuração), e em alto contraste usa as cores do sistema. Tem foco que cresce, sons e animações (o painel entra deslizando, as linhas vêm em cascata e ao fechar ele some suavemente). Nesta alpha ele abre também **fora da sessão**, como prévia com um selo no topo, para testar sem ligar o modo console (nela o limite de FPS não aparece e "Voltar ao PC" vira "Fechar menu"). (#120)
- Interface Console redesenhada, com cara de console: barra no topo com três abas (Início, Sessão e Sistema) que você troca com LB/RB (L1/R1 no PlayStation) com uma animação de deslize, blocos das telas que mostram o que vai acontecer com cada monitor, ajustes rápidos com ícones e foco que cresce ao passar. Início traz o banner com Jogar agora e um resumo do setup atual (tela de jogo, áudio, iniciador e HDR/VRR), que abre cada escolha. (#117)
- Plano de fundo do modo Console: por padrão, uma colagem com as capas dos seus jogos instalados na Steam sob um gradiente escuro (o app só lê as imagens que a Steam já baixou; nada é embutido). Dá para trocar por só o gradiente ou por uma imagem sua, em Sistema → Plano de fundo. (#117)
- Sons na interface Console ao mover o foco, escolher e voltar (sons criados pelo próprio app, em volume baixo). Dá para desligar em Ajustes → Sons da interface. (#117)
- Atalhos do controle à sua escolha: o botão que abre o Console Mode, o do menu da sessão e o de voltar ao PC agora são configuráveis em Ajustes (basta segurar os botões que você quer e soltar no mesmo controle). A captura não mistura botões de controles diferentes. Nenhum vem ligado: na primeira abertura desta versão o app mostra a configuração, com uma sugestão para cada ação (Home, Select + Y e Start + Select). Um mesmo botão não pode servir para duas ações. Quem usava o botão Home ou Start + Select precisa escolher de novo. (#116)
- Ajustes → "Receber versões de teste (alpha e beta)": qualquer pessoa pode entrar nos testes das próximas versões pelo próprio app. Desligado por padrão; ao ligar, o app avisa que a versão pode ter bugs.

### Correções
- Menu da sessão: se o Windows não conseguir ativar a janela escolhida, o menu continua aberto para tentar de novo. (#120)
- Steam: ao voltar ao PC (botão, menu, atalho, link `stop` ou saindo do Big Picture) o Big Picture é sempre fechado e a Steam é chamada para fechar do jeito normal, o "Sair" dela, sem encerrar o processo à força. Antes ela ficava aberta e costumava ficar bugada. Não fecha a Steam se houver um jogo rodando, e dá para desligar em Ajustes → "Fechar a Steam ao voltar ao PC". (#121)
- Menu da sessão: o aviso que mostra o atalho no início da sessão não fica mais preso na tela; ele some sozinho depois de alguns segundos. (#114)
- Controles: um controle que manda leituras impossíveis pelo driver HID genérico (muitos botões apertados ao mesmo tempo, direcional preso) agora é ignorado também quando o Windows o expõe por Windows.Gaming.Input. O log avisa, e reabrir o app tenta de novo. (#115)
- Interface Console: navegar pelo controle não trava mais. "Para cima" (e "para baixo") funciona também quando o bloco de destino não está na mesma coluna, o foco não para mais em contêineres invisíveis e, ao trocar de aba, ele cai no primeiro item dela. (#117)
- Telas: um monitor girado (em retrato) mantém a rotação no backup do layout, então restaurar a mesa devolve o monitor em retrato. Antes a rotação nunca era salva nem restaurada. (#108)
- Playnite: quando ele demora para abrir, o app não volta mais para o PC depois de alguns segundos. Se o Playnite troca a janela de carregamento pela principal, o Console Mode passa a acompanhar a nova e só restaura a mesa quando o Playnite fecha de verdade. (#83)
- Áudio: se a troca da saída falhar, a sessão continua em vez de ser desfeita depois de as telas já terem sido trocadas. (#109)
- Telas: a tela principal vem da flag do próprio Windows, então com telas clonadas não há mais ambiguidade. (#110)

### Por trás dos panos
- Publicar uma versão estável agora também abre o PR de atualização no winget (`winget install lippdev.ConsoleMode`). Versões de teste ficam de fora. (#106)
- O código não cita mais o MultiMonitorTool nem o SoundVolumeView, e a limpeza dos arquivos antigos deles na pasta `tools` saiu: quem atualiza direto da 1.5 mantém esses dois arquivos até apagá-los à mão. (#119)
- O pacote embute só o rtss-cli; sobras de MultiMonitorTool/SoundVolumeView não entram mais no executável. (#110)

## [1.6.0-alpha.2]
### Mudanças
- A 1.6 é só código do projeto: saiu também a opção de voltar ao MultiMonitorTool / SoundVolumeView, e os arquivos antigos deles na pasta `tools` são apagados ao abrir o app. (#91)
- Telas e áudio são controlados pelas APIs do próprio Windows desde a 1.6.0-alpha.1; veja as notas dela abaixo. (#97, #98, #99)

### Atenção: versão alpha
- Ainda não validada em muitos setups de monitores e TV. Se algo falhar, volte para a 1.5.0 e conte pelo botão de feedback (anexe o `consolemode.log`). Quem usa a 1.5.0 estável não recebe esta versão automaticamente.

## [1.6.0-alpha.1]
### Novidades
- Telas e áudio agora são controlados pelas APIs do próprio Windows. O app não embute mais o MultiMonitorTool nem o SoundVolumeView, da NirSoft: o pacote fica só com código do projeto e o rtss-cli (MIT), o que abre caminho para assinar o executável e reduz alertas falsos de antivírus. (#91, #97, #98, #99)
- As telas salvas, a saída de áudio escolhida e o backup da mesa continuam valendo: os identificadores são os mesmos de antes.

### Atenção: versão alpha
- Esta versão ainda não foi validada em muitos setups de monitores e TV. Se algo falhar ao ligar a TV, desligar as outras telas ou restaurar a mesa, volte para a 1.5.0 e conte o que aconteceu pelo botão de feedback (anexe o `consolemode.log`).
- Quem usa a 1.5.0 estável não recebe esta versão automaticamente.

## [1.5.1]
### Novidades
- Ajustes → "Receber versões de teste (alpha e beta)": entre nos testes da 1.6 pelo próprio app. A 1.6 controla telas e áudio com código próprio, sem as ferramentas da NirSoft. Desligado por padrão; ao ligar, o app avisa que versões de teste podem ter bugs.

## [1.5.0]
### Novidades
- Interface Console: tela inicial e Ajustes em tela cheia, pensados para o controle (direcional/analógico, A/B) com controles Xbox e PlayStation. O modo Automático escolhe essa interface sempre que há um controle conectado. (#41, #42, #47)
- Menu da sessão sobre o jogo: segure Select + Y (Create + △ no PlayStation) para volume, resolução, saída de áudio, limite de FPS, HDR, "Voltar ao PC" e "Sair do Console Mode", em blocos na horizontal. Um aviso no canto lembra a combinação quando o jogo começa. (#46, #64)
- Atalhos do sofá: com o app na bandeja, segure o botão Home para entrar no modo console; durante a sessão, Start + Select volta para o PC. Funcionam também com DualSense e DualShock 4 via HID, sem Steam Input. (#61)
- Automação: links `consolemode://start`, `stop`, `show` e `menu`, `ConsoleMode.exe --stop` e uma API de controle local pelo named pipe `\.\pipe\ConsoleMode.Control`. Por @nextestudios. (#23, #24)
- Ajustes → "Testar controle" mostra ao vivo o que o Windows lê de cada controle e copia um diagnóstico; "Entrar ao conectar um controle"; pasta do Playnite manual para instalações portáteis; "Outros apps do desenvolvedor" (WakeOn, Next Boost). (#63)
- Botão de feedback que abre uma issue no GitHub já preenchida, notas da versão no idioma da interface e interface em espanhol. O instalador pergunta o idioma.

### Correções
- Atualização: o download não esgota mais o tempo em conexões lentas, e a interface Console consegue instalar a atualização, não só encontrar. (#49, #58)
- A navegação pelo controle nos Ajustes da interface Console não pula mais linhas nem desenha o anel de foco no lugar errado, e os botões do aviso de atualização têm anel de foco visível (preto). (#60, #73)
- Controles: um controle com falha não silencia mais os outros, e controles que o Windows lista com atraso (PlayStation, Bluetooth) passam a ser detectados.
- Os itens do menu da bandeja voltaram a funcionar, o app espera a tela de jogo ligar antes de desligar as outras e a janela normal do Steam não é mais confundida com o Big Picture.

### Atualizando da 1.4.0
- O app mostra o aviso: clique em **Atualizar agora**. As configurações são mantidas.
- Se a atualização a partir da 1.4.0 falhar com "HttpClient.Timeout of 15 seconds elapsing" (conexão lenta), baixe o instalador abaixo uma vez. Esse erro é do atualizador da 1.4.0 e está corrigido a partir da 1.5.0.

## [1.5.0-beta.11]
### Novidades
- Menu da sessão (Select + Y) com layout horizontal: blocos lado a lado e "Voltar ao PC" / "Sair do Console Mode" embaixo. No volume, A entra no ajuste (◀ ▶ muda, □/X deixa mudo, A ou B sai). (#64)
- Aviso no canto da tela do jogo alguns segundos depois de entrar: mostra qual combinação abre o menu (Select + Y, ou Create + △ no PlayStation). Não tira o foco do jogo. (#64)
- Ajustes → "Outros apps do desenvolvedor": WakeOn (automação com Wake-on-LAN) e Next Boost (otimização do Windows). (#63)

### Correções
- Menu da sessão: com controle de PlayStation, o menu abria mas o controle não respondia dentro dele. Agora o menu lê o controle direto por HID, mesmo com o jogo em primeiro plano. (#64)

### Versão beta
- Esta beta é a versão principal para download. Quem usa a 1.4.0 ou uma beta anterior recebe o aviso dentro do aplicativo: basta clicar em **Atualizar agora**. As configurações são mantidas. Quem está na beta.8 e vê o erro de tempo esgotado ao atualizar: baixe o instalador abaixo uma vez.

## [1.5.0-beta.10]
### Correções
- Select + Y (menu sobre o jogo) e Start + Back (voltar pra mesa) agora funcionam com controles de PlayStation (DualSense e DualShock 4, USB ou Bluetooth) sem Steam Input: o app lê o controle direto por HID. No controle da Sony: Create/Share + Triângulo abre o menu; Options + Share volta pra mesa; o botão PS vale como Home. (#61)
- Esses atalhos também paravam de funcionar quando "Abrir com o botão Home do controle" estava desligado. (#61)
- Ajustes na interface Console: navegando com o controle, "Como desligar as outras telas" era pulada e o anel de foco aparecia no lugar errado. (#60)

### Versão beta
- Esta beta é a versão principal para download. Quem usa a 1.4.0 ou uma beta anterior recebe o aviso dentro do aplicativo: basta clicar em **Atualizar agora**. As configurações são mantidas. Quem está na beta.8 e vê o erro de tempo esgotado ao atualizar: baixe o instalador abaixo uma vez.

## [1.5.0-beta.9]
### Correções
- Atualização: o download não falha mais com "HttpClient.Timeout of 15 seconds elapsing" em conexões lentas. Agora só é cancelado se ficar 30 s sem receber dados. Quem está na beta.8 e recebe esse erro: baixe o instalador abaixo uma vez; as próximas atualizações pelo app funcionam. (#58)
- Tela inicial Desktop: "Controle detectado" virou um aviso temporário (toast) que aparece por alguns segundos quando um controle conecta, em vez de ficar fixo no cabeçalho. (#58)

### Versão beta
- Esta beta é a versão principal para download. Quem usa a 1.4.0 ou uma beta anterior recebe o aviso dentro do aplicativo: basta clicar em **Atualizar agora**. As configurações são mantidas.

## [1.5.0-beta.8]
### Correções
- Tela inicial Desktop: o aviso "aperte A para o modo console" fica limitado em largura, com reticências, e mostra o texto completo ao passar o mouse; traduções longas não esticam mais o cabeçalho. (#56)

### Versão beta
- Esta beta é a versão principal para download. Quem usa a 1.4.0 ou uma beta anterior recebe o aviso dentro do aplicativo: basta clicar em **Atualizar agora**. As configurações são mantidas.

## [1.5.0-beta.7]
### Novidades
- Ajustes → "Testar controle": mostra ao vivo o que o Windows entrega de cada controle (origem, botões por índice, D-pad, analógicos) e copia um diagnóstico para a issue. O log de abertura lista os controles. Para quem o controle aparece mas não responde (DualSense com Steam aberto, por exemplo).
- API de controle local: com o app aberto, o named pipe `\\.\pipe\ConsoleMode.Control` recebe uma linha JSON (`status`, `start`, `stop`, `show`) e responde com o estado (ativo, restaurando, modo, versão). Só o usuário logado e o LocalSystem conectam. Por @nextestudios. (#24)
- `ConsoleMode.exe --stop` restaura a mesa pela linha de comando, como o `consolemode://stop`. Por @nextestudios. (#23)

### Correções
- Controle: um dispositivo que falha na leitura não silencia mais os outros; controles que o Windows expõe como Gamepad sem XInput responder passam a ser lidos (antes eram pulados); DualSense/DualShock via HID caem no mesmo caminho quando o XInput está vazio.
- Interface Console: o aviso de atualização agora tem um jeito de instalar, não só de encontrar. Antes o botão "Atualizar agora" só existia na tela Desktop; na Console, "Procurar agora" achava a versão nova e não dava pra fazer nada com ela. (#49)

### Versão beta
- Esta beta é a versão principal para download. Quem usa a 1.4.0 ou uma beta anterior recebe o aviso dentro do aplicativo: basta clicar em **Atualizar agora**. As configurações são mantidas.

## [1.5.0-beta.6]
### Novidades
- Interface Desktop navegável pelo controle: D-pad/analógico movem, A ativa (listas, interruptores, cards), B fecha a lista ou volta de Ajustes, Start abre/fecha Ajustes, Y vai para a interface Console; no tutorial, A avança e B pula. Baseado no PR #17 de @nextestudios.

### Correções
- O controle deixava de responder de vez se um controle desconectasse no meio de uma leitura; agora a leitura só pula a amostra. Também vindo do PR #17. (#47)
- Navegação por controle: o primeiro toque só mostra o anel de foco; em listas roladas o foco cai na ordem de tabulação quando a busca espacial não acha nada; diagonais no D-pad contam como vertical; a leitura só vale com a janela em primeiro plano (verificação por janela, não por evento).
- Menu da sessão: com o jogo aberto, segure Select + Y para abrir um menu sobre o jogo com volume, resolução, saída de áudio, limite de FPS, HDR, "Voltar ao PC" e "Sair do Console Mode". Também por `consolemode://menu`.

### Versão beta
- Pré-release: quem usa uma 1.5.0-beta recebe o aviso dentro do aplicativo. Quem está na 1.4.0 não recebe; para testar, baixe os arquivos abaixo.

## [1.5.0-beta.5]
### Novidades
- Interface Console: os ajustes de lista (abrir em, áudio, resolução, FPS, como desligar, idioma, interface) abrem um seletor com todas as opções, com foco na atual; A escolhe, B volta. Antes era preciso ir apertando A para ciclar.
- Na interface Desktop, com um controle detectado, aparece "aperte A para o modo console"; A ou Start trocam a interface.
- Interface em espanhol. Sem escolha salva, o app segue o idioma do Windows (português, espanhol ou inglês). Adicionar um idioma agora é só incluir um `Strings.<código>.json`.

### Correções
- O modo Automático não via controles que o Windows lista com atraso (PlayStation, Bluetooth) e abria em Desktop. Agora o app detecta de novo quando um controle aparece e também 1,5 s e 4 s após abrir.
- Na interface Console, o controle às vezes não respondia até trocar de tela: o listener não ligava na primeira vez.

### Versão beta
- Pré-release: quem usa uma 1.5.0-beta recebe o aviso dentro do aplicativo. Quem está na 1.4.0 não recebe; para testar, baixe os arquivos abaixo.

## [1.5.0-beta.4]
### Novidades
- Opção "Entrar ao conectar um controle" (desligada por padrão): com o app na bandeja, ligar ou conectar um controle entra no modo console. Ignora os primeiros 15 s após abrir e 30 s após restaurar.

### Versão beta
- Pré-release: quem usa uma 1.5.0-beta recebe o aviso dentro do aplicativo. Quem está na 1.4.0 não recebe; para testar, baixe os arquivos abaixo.

## [1.5.0-beta.3]
### Novidades
- Ajustes → "Pasta do Playnite": escolha o Playnite.FullscreenApp.exe manualmente para instalações portáteis, que a detecção automática não encontra.

### Correções
- O idioma escolhido no instalador agora vale para o aplicativo. Sem escolha salva, o app segue o idioma do Windows (português → pt-BR; qualquer outro → inglês) em vez de abrir sempre em português.

### Versão beta
- Pré-release: quem usa a 1.5.0-beta.1 ou beta.2 recebe o aviso dentro do aplicativo. Quem está na 1.4.0 não recebe; para testar, baixe os arquivos abaixo.

## [1.5.0-beta.2]
### Novidades
- Segurar o botão Xbox do controle por 1 segundo, com o app na bandeja, entra no modo console sem tocar no PC. Durante a sessão, segurar Start + Select por 1 segundo volta ao PC. Só controles Xbox (XInput); pode ser desligado em Ajustes.
- Opção "Toque curto no botão Xbox": o app desliga o atalho do controle para a Game Bar e avisa se a Steam também estiver usando o botão.
- Interface Console: cartões grandes em tela cheia, navegados pelo controle (D-pad ou analógico, A, B, Start, Y) ou pelo teclado, com ajustes rápidos que trocam de valor ao apertar A. Em Ajustes → Interface escolha Automático (Console quando há controle), Desktop ou Console; um botão na tela troca na hora.
- Links `consolemode://start`, `consolemode://stop` e `consolemode://show` para automação (Stream Deck, launchers, scripts).

### Versão beta
- Pré-release: quem usa a 1.5.0-beta.1 recebe o aviso dentro do aplicativo. Quem está na 1.4.0 não recebe; para testar, baixe os arquivos abaixo.

## [1.5.0-beta.1]
### Novidades
- Botão de feedback na tela inicial: abre uma issue no GitHub já preenchida com a versão do aplicativo e do Windows, para enviar sugestões e relatar bugs.
- O aviso de nova versão mostra as novidades no idioma da interface.
- O instalador pergunta o idioma, já sugerindo o do Windows. As atualizações feitas pelo aplicativo mantêm a escolha anterior.

### Correções
- Os itens do menu do ícone na bandeja voltaram a funcionar.
- O aplicativo espera a tela do jogo ligar antes de desligar as demais.
- A janela comum da Steam não é mais confundida com o Big Picture.
- As informações do resumo na tela inicial quebram linha em vez de ficarem cortadas.
- O atalho de um clique agora se chama "Console Mode 1 Click".

### Versão beta
- Esta beta é a versão principal para download. Quem usa a 1.4.0 recebe o aviso dentro do aplicativo: basta clicar em **Atualizar agora**. As configurações são mantidas.
- Depois de atualizar, o aplicativo também avisa sobre as próximas betas, além da 1.5.0 final.

## [1.4.0]
### Novidades
- Interface em inglês (Estados Unidos), além do português do Brasil. O idioma é escolhido em Ajustes e muda na hora, sem reiniciar o aplicativo.

### Correções
- Os nomes das resoluções ("Não alterar", "(cache)", "(estimado)") e os botões Ativado/Desativado agora acompanham o idioma escolhido.
- Resoluções guardadas em cache não perdem mais a indicação "(cache)" quando aparecem junto das resoluções estimadas.
- O aviso de nova versão mostra o primeiro item das novidades, e não mais o título "Novidades".

### Como atualizar
- Quem usa a 1.3.0 recebe o aviso dentro do aplicativo: basta clicar em **Atualizar agora**. A versão instalada se atualiza sozinha e a portátil troca o próprio arquivo e reabre.
- As configurações são mantidas. O idioma continua em português até você escolher **English** em Ajustes.

## [1.3.0]
### Novidades
- Interface nativa para escolher em qual tela jogar e o que fazer com as demais.
- Organização das telas conforme a posição real delas na Área de Trabalho.
- Navegação com controle, tutorial inicial e confirmação para ajudar a evitar uma tela sem imagem.
- Ajustes para resolução, taxa de atualização, áudio, HDR, VRR e limite de quadros por segundo.
- Instalador por usuário, sem exigir permissões de administrador, além da versão portátil.
- Aviso de novas versões pelo GitHub, com atualização para as versões instaladas e portáteis.
