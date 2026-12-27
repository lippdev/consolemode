# Console Mode 2.0 para Windows x64

Avaliação de 27/12/2026 · Base publicada [2.0.0-beta.4](https://github.com/lippdev/consolemode/releases/tag/v2.0.0-beta.4) · [f234f0f](https://github.com/lippdev/consolemode/commit/f234f0f9b2900c431e639898db530b741bc0407b)

## Decisão recomendada

**Preparar uma Beta 5 de estabilização. Adiar a versão estável até validar a atualização e a recuperação do desktop.** Há um caminho funcional para jogar no Windows, com confirmação externa em uma configuração complexa. Uma atualização direta da Beta 4 para a estável não apareceria no app já distribuído. As alterações abaixo já passaram pelo CI do GitHub (ver **Situação atual**). A versão ainda não mudou e falta testar em hardware.

O alvo é Windows x64. A experiência de tela inteira do Windows (FSE) segue desligada por padrão. Do [pedido de Linux e macOS](https://github.com/lippdev/consolemode/issues/74), o Linux tem uma [prévia experimental para CachyOS](LINUX.pt-BR.md) e o macOS segue no planejamento, assim como o [uso de várias telas de jogo simultâneas](https://github.com/lippdev/consolemode/issues/112). A lógica em Rust ajuda a separar regras do sistema, mas a janela, o controle de telas, o áudio e a integração com o Windows ainda dependem da plataforma.

## Situação atual

Execuções de 27/12/2026 na branch `feat/v2-linux-cachyos`, no commit [74f57f1](https://github.com/lippdev/consolemode/commit/74f57f1a04ee6a2af4d4f71ff8253e3c54e5f8be). Alterações posteriores a esse commit precisam de uma nova execução.

| Frente | Validado no GitHub Actions | O que não cobre |
| --- | --- | --- |
| [Windows (correções para a Beta 5)](https://github.com/lippdev/consolemode/actions/runs/52063202996) | 679 testes .NET, testes do workspace Rust, atualização a partir da Alpha 2 e da 1.7.1 e o ensaio Beta 4 → Beta 5 → 2.0.0. As versões do ensaio são temporárias e nada foi publicado. | Hardware, o instalador que será distribuído e o build do app WinUI 1.x. |
| [Linux experimental (CachyOS)](https://github.com/lippdev/consolemode/actions/runs/52063202944) | Build, testes com controle SDL3 virtual, sessões no X11 com PulseAudio, pacote instalado e removido no CachyOS com KWin virtual e PipeWire. | GPU, telas, TV, áudio, controles e iniciadores reais. |

Pendências P0/P1 antes da entrega:

- [ ] Subir a versão do workspace e o lockfile para `2.0.0-beta.5`.
- [ ] Abrir o pull request e passar no build do app WinUI 1.x (**CI**) e no **CodeQL**.
- [ ] Testar em hardware físico, no Windows e no CachyOS, pelo [roteiro manual](../TESTING.md).

## Evidências da Beta 4

| Evidência | O que ela sustenta | Limite |
| --- | --- | --- |
| [Release de 21/12](https://github.com/lippdev/consolemode/releases/tag/v2.0.0-beta.4) | O instalador principal e seu SHA-256 estão disponíveis. O GitHub registrava 68 downloads do executável na consulta. A [1.7.1](https://github.com/lippdev/consolemode/releases/tag/v1.7.1) continuava estável. | Downloads podem se repetir e incluem automações. Não permitem inferir usuários ativos, instalações completas ou taxa de falhas. |
| [CI da revisão publicada](https://github.com/lippdev/consolemode/actions/runs/50872696957) | Build Windows, suíte Rust e verificações de instalação a partir da Alpha 2 e da 1.7.1 concluídas com sucesso. | A Alpha 2 foi reconstruída a partir de uma revisão fixa. O runner não anexou o instalador público. O resultado vale para o commit e precede estas edições. |
| [Retorno de vvoolfie na #242](https://github.com/lippdev/consolemode/issues/242#issuecomment-7947374849) | Atualização pelo app. Dois ciclos a frio com Windows 11, Playnite, Home Assistant e projetor JMGO. Uma ação de início por ciclo. Sessões ativas em 15 e 16 s, projetor ligado em 31 e 33 s, 4K a 120 Hz, HDR e VRR. Encerramento em 1 s, desktop restaurado e instância manual do Playnite preservada. | Uma configuração. Não houve recusa de modo pelo driver nem falha de restauração nos dois ciclos. A ausência intencional do fone Bluetooth não comprova o caso de HDMI inativo. |
| [Relato de PLEXX-DE na #240](https://github.com/lippdev/consolemode/issues/240) | A Beta 2 passou a listar saídas HDMI inativas e aguardar a saída após ligar a TV. | Falta confirmação no Windows 10 22H2 com a TV desativada no começo. Uma reprodução equivalente serve para decidir a entrega se o autor não estiver disponível. |

As quatro issues acima estavam abertas no levantamento. A #242 tem confirmação positiva das três correções da Beta 4 e uma sugestão de bandeja. A #240 ainda pede evidência. As outras duas são solicitações de expansão de escopo.

## O que mudou após a Beta 4

| Área | Risco observado e ajuste | Validar |
| --- | --- | --- |
| Atualizações | O cliente publicado só lê pré-lançamentos. O novo cliente principal prefere uma versão estável compatível, respeita o canal e a identidade da instalação e exige instalador e checksum da mesma tag. Verifica novamente a sessão ao terminar o download. Uma oferta retirada pode ser consultada de novo. | Passagem em duas etapas, canal estável, erro de hash, versão retirada e sessão iniciada durante o download. |
| Instalação | Versão estável passa a usar o nome Console Mode no Windows e no app. O empacotador já aceitava versões sem sufixo. A opção `-PrimaryOnly` evita gerar o pacote paralelo para distribuição. O teste do instalador também cobre um perfil 2.x pré-existente. | Rodar o CI do próximo commit e verificar o binário final. Conferir desinstalação em instalações que já registraram a Home experimental. |
| Dados | Falha de leitura podia importar o perfil antigo por cima do atual. O app agora diferencia ausência e erro, bloqueia gravações e sessões quando não consegue proteger o perfil, preserva backups e exibe falha de salvamento. O perfil do jogo grava apenas o campo editado, mantém valores fora dos presets e separa o limite de FPS da sessão. | Perfil íntegro, corrompido, bloqueado, modo ultrawide, limite personalizado e retorno ao RTSS. |
| Segurança da sessão | A confirmação da imagem exige resposta dentro do prazo e o modo de vídeo solicitado ativo. O arquivamento de uma disposição antiga aguarda as restaurações de áudio, HDR, VRR e Home. O aviso de recuperação espera a abertura da janela quando o app inicia na bandeja. | Perda de sinal, modo alternativo, recusa, cancelamento, queda do processo, falhas simultâneas e recuperação sem repetir scripts. |
| Ícones e RTSS | Para exibir o contador do RTSS, o app precisa registrar a alteração antes. Se só a visibilidade dos ícones ou o limite de FPS não voltar, o app guarda o estado anterior em `session-recovery-*.json` e pede conferência manual. | Windows Explorer indisponível, RTSS removido e integridade do backup. |
| Automação e bandeja | A escolha do iniciador padrão passa a atender WakeOn, `consolemode://start` e o atalho 1 Click. Jogar manualmente não troca o padrão. Comandos repetidos deixam o jogo em foco. A volta à bandeja é opcional, desligada de início e depende de encerramento limpo e ícone disponível. | Steam, Playnite e app próprio, ícone indisponível, restauração com aviso, abertura pelo controle e comando durante edição. |
| Interface | Fundo do item e confirmação em toda sessão passam a ser gravados. Controles sem implementação para vibração e escala saem da interface. A restauração de áudio é automática. Falha de enumeração de telas não oferece monitores fictícios. | Verificar foco, menu, idioma, fontes, controle e mouse, especialmente em janelas baixas e monitores ultrawide. |
| Diagnóstico | A rotação dos logs respeita linhas UTF-8 e limita também o espelho temporário. URLs saem do diagnóstico, inclusive tokens no caminho de webhooks. A mensagem diferencia cópia do relatório e gravação em disco. | Relatório com nomes acentuados e URLs fictícias. Revisar antes de compartilhar. |

## Caminho até a estável

1. **Construir a próxima prévia em Windows dedicado.** Atualizar a versão do workspace e o lockfile apenas ao preparar a entrega. Repetir no commit da entrega as suítes Rust e .NET e a verificação de instalação em runner descartável. Verificar assinatura, checksum final e se o executável instalado corresponde ao aprovado.
2. **Ensaiar a atualização.** Cobrir 1.7.1 com e sem pré-lançamentos, Beta 4 → Beta 5 → estável, atualização seguinte da estável e retorno à 1.7.1. A 1.7.1 portátil e a instalação paralela exigem instruções próprias. Seguir [Entrega](RELEASE.md). Manter a última prévia pública após a estável para alcançar betas antigas.
3. **Reproduzir os cenários que afetam o desktop.** Validar a #240, repetir a #242 inclusive com falhas induzidas, e confirmar retorno de telas, áudio, HDR, VRR, ícones e RTSS. Se o dispositivo necessário continuar ausente, verificar que o backup está íntegro e que o aviso permite identificar a próxima ação.
4. **Percorrer a jornada completa.** Com perfil novo e importado, usar Steam, Playnite e app próprio. Cobrir jogos na tela inicial, menu de sessão, troca e fechamento de janelas, bandeja, controle físico e mouse. Conferir instalação e retorno ao desktop em Windows 10 e 11. Registrar resultados no [roteiro manual](../TESTING.md).
5. **Revisar a integração com a principal.** Na consulta, `main` tinha 67 commits exclusivos e `v2-config` tinha 12. A contagem inclui merges, documentação e mudanças C#. As duas linhas mexeram em guias, registro de mudanças, roteiro de testes e, com esta revisão, catálogos. Conciliar os arquivos sem substituir a árvore da 1.7.1. A versão C# desta branch antecede o filtro de alphas da 1.7.1. Usar a [tag distribuída](https://github.com/lippdev/consolemode/blob/v1.7.1/src/ConsoleMode/Services/UpdateChannel.cs) como referência. Revisar também os lançamentos por tag, o WinGet e os links nos seis READMEs.

**Critério para liberar** — aprovar o mesmo instalador que será distribuído, sem perda de perfil, segunda instalação principal inesperada, sessão interrompida pelo atualizador, bloqueio sem recuperação ou alteração persistente indevida no desktop. Se um desses pontos falhar, manter o canal de prévia. Um prazo fixo ou um número de downloads não substitui essas verificações.

Esta avaliação usa inspeção de código, metadados do repositório e as execuções de CI citadas. Os casos manuais de regressão ainda não foram executados em hardware. Não houve publicação nem alteração de versão.
