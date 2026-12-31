# Entrega do Console Mode 2 para Windows x64

Consulte [a avaliação de prontidão](PRONTIDAO.md) antes de escolher uma versão para publicar.

## Atualizações

| Instalação atual | Caminho para a 2.0 |
| --- | --- |
| 1.7.1 instalada, com pré-lançamentos | O botão de atualização oferece Beta ou RC de número maior. A tag da 1.7.1 exclui Alpha. |
| 1.7.1 instalada, sem pré-lançamentos | Aguarda uma versão estável. A 2.0 estável pode substituir a 1.7.1 diretamente. |
| 1.7.1 portátil | Sem um executável portátil correspondente, o aviso abre a página da versão. A instalação da 2.0 e a migração dos dados portáteis são manuais. |
| Beta 4 ou anterior, instalação principal | Só encontra pré-lançamentos. Precisa de uma última prévia com o novo atualizador ou da instalação manual da estável. |
| Próxima prévia, instalação principal | Prefere uma estável 2.x mais nova. Sem uma estável elegível, aceita Beta ou RC superior. |
| 2.0 estável instalada | Recebe somente estáveis 2.x mais novas. |
| Instalação paralela com `ConsoleMode2.exe` | Só procura o instalador paralelo. A passagem ao instalador principal é manual e pode substituir a 1.x instalada. |

**Preserve um caminho para a Beta 4.** Mantenha pública a última prévia compatível mesmo depois da publicação da estável. Se virar rascunho, clientes antigos que consultam apenas pré-lançamentos perdem a etapa intermediária. O app lê as 30 versões mais recentes. Mantenha instruções para instalação manual nas notas da versão.

A instalação principal preserva AppId, pasta, executável `ConsoleMode.exe`, protocolo e integração com a inicialização da 1.7.1. O perfil existente de `%LOCALAPPDATA%\ConsoleMode2` tem prioridade. Só a ausência de `config.json` permite importar uma cópia de `%LOCALAPPDATA%\ConsoleMode\config.json`. Para voltar, encerre a sessão, guarde os dois perfis, desinstale a 2.0 e reinstale a 1.7.1. Mudanças feitas na 2.0 ficam no perfil dela. Reconfira a inicialização, os atalhos e o protocolo depois da reinstalação.

## Novidades na primeira abertura

Antes de compilar uma versão, inclua a seção `## [VERSÃO]` correspondente em `CHANGELOG.md` e `CHANGELOG.en-US.md`. Coloque primeiro os destaques em tópicos curtos. O app inclui as notas locais no executável e procura a seção exata da versão instalada. O texto de `Unreleased` e as notas salvas para outra versão ficam de fora.

Para um resumo com ícones próprios em todos os idiomas, siga o exemplo da Beta 5 em [whats_new.rs](../../crates/cm-app/src/whats_new.rs) e traduza os destaques nos catálogos. Em versões sem esse resumo, o app usa até 12 itens da seção publicada ou das notas salvas em `whatsnew.json` pelo atualizador. O arquivo local fica disponível para rever a versão em **Sistema → Atualizações → Ver as novidades**. A página externa usa a tag do repositório oficial.

Na Beta 5, `lastRunVersion` identifica quem veio de uma beta anterior da mesma versão. O canal de pré-lançamentos da 1.7, por si só, não indica que o perfil já usou a 2.0. Para oferecer o tour em outra beta, associe um destino de [update_tour.rs](../../crates/cm-app/src/update_tour.rs) a cada destaque da nova versão. Sem esse mapeamento, a atualização abre o resumo.

Confira o convite do Ko-fi em perfis novos e antigos sem `supportInviteShown`. Ele deve aparecer uma única vez após a animação, antes do tour ou das novidades. Fechar o app no convite deve preservar o tour ou as novidades para a próxima abertura.

Confira o tour completo num perfil novo e as novidades num perfil da beta anterior. Reabra o app depois de concluir ou pular. A apresentação automática deve aguardar a janela em primeiro plano e aparecer uma vez. Confira também a instalação manual sem acesso à rede.

## Arquivos e integridade

- Distribua apenas **ConsoleMode-Setup-x64.exe** e **ConsoleMode-Setup-x64.exe.sha256**. O instalador paralelo continua disponível para o ensaio de atualização da Alpha 2 no CI.
- Use a tag canônica `v` seguida da versão do workspace, sem metadados de build. Para uma prévia, use `v2.0.0-beta.N` ou `v2.0.0-rc.N` e marque *Pre-release*. Para a estável, use `v2.0.0` e desmarque a opção.
- Os dois arquivos devem pertencer à mesma tag de `lippdev/consolemode`. O checksum contém `<64 dígitos hexadecimais>  ConsoleMode-Setup-x64.exe`. Calcule-o depois de qualquer assinatura do executável. Confira também o digest SHA-256 do GitHub, obrigatório para o botão da 1.7.1.
- A verificação ao iniciar respeita `checkUpdates`. A instalação depende de ação do usuário. O app confere o hash, verifica de novo se há sessão ativa e chama o instalador com `/SILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS`.
- As regras estão em [cm-core](../../crates/cm-core/src/update.rs) e [cm-platform](../../crates/cm-platform/src/update.rs). Confira também o [atualizador efetivamente distribuído na 1.7.1](https://github.com/lippdev/consolemode/blob/v1.7.1/src/ConsoleMode/Services/UpdateChannel.cs).

## Gerar os arquivos em ambiente de validação

A FSE continua desativada. O pacote inclui o ativador para instalações anteriores.

### Executável e instalador

Precisa de Rust, CMake (o do Visual Studio serve; o script acha sozinho) e, para o instalador,
o [Inno Setup 6](https://jrsoftware.org/isinfo.php) (`winget install JRSoftware.InnoSetup`).

```powershell
.\build\Publish-ConsoleMode2.ps1 -Target Installer -PrimaryOnly -OutputDirectory .\dist\v2\candidata
.\build\Publish-ConsoleMode2.ps1 -Target Exe
```

Use uma pasta de saída nova por candidata. `-PrimaryOnly` evita gerar o pacote paralelo e preserva arquivos antigos que já estejam na pasta. A versão vem de `Cargo.toml`. Confira também `Cargo.lock`, pois o empacotador usa `--locked`.

### Ícone

`crates/cm-app/assets/ConsoleMode2.ico` é o `src/ConsoleMode/Assets/Intro/logo.png` (256×256) convertido
para um `.ico` com 16, 24, 32, 48, 64, 128 e 256 px (Pillow: `Image.open(png).save(ico, sizes=[...])`).

### Notices de terceiros

`docs/v2/THIRD_PARTY_NOTICES.md` tem uma tabela gerada do `cargo metadata`. Depois de mudar dependências:
`.\build\Generate-Notices2.ps1` (e `-Check` para só conferir; o Publish já confere).

## Preparar o rascunho

1. Confira o SHA da revisão aprovada em **Console Mode 2 Beta Build** e gere o pacote num checkout limpo desse commit. O workflow da 2.0 valida a instalação em Windows e não publica binários no repositório público.
2. Confira o instalador que será distribuído, seu hash e o [roteiro manual](../TESTING.md). Registre o SHA da fonte e o hash final. A build do runner e a build preparada para distribuição podem ser arquivos distintos.
3. Prepare um rascunho do GitHub Releases apontando para o commit exato. Confira a versão, o indicador de pré-lançamento e os dois arquivos principais. Evite criar uma tag avulsa. O workflow `release.yml` de tags `v*` pertence ao produto C# e pode gerar o instalador errado.
4. Antes da estável, confira o fluxo de WinGet em `main`, a assinatura, os links dos seis READMEs e o plano de reversão. Publicar uma estável pode acionar o envio ao WinGet. A autorização para publicar é uma decisão separada.
5. Depois de uma publicação autorizada, confirme pelo feed público e pelo instalador real as rotas da tabela. Atualize os links de download antes de retirar uma versão antiga. Preserve a última prévia com a transição para a estável.
