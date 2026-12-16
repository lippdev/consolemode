# Console Mode 2.0 Beta para Windows x64

## Atualizações

O instalador principal **ConsoleMode-Setup-x64.exe** usa o AppId, a pasta e o nome do executável da 1.7.1. Quem habilitou pré-lançamentos pode aceitar a beta em **Atualizar agora**. O GitHub precisa fornecer o digest SHA-256. A edição portátil abre a página da versão para download manual.

O instalador **ConsoleMode2Alpha-Setup-x64.exe** atualiza a instalação separada da Alpha 2, mantendo a 1.x. Os dois instaladores usam o mesmo binário Rust e cada um precisa do arquivo de mesmo nome com o sufixo .sha256.

A 2.0 usa o perfil existente em %LOCALAPPDATA%\ConsoleMode2. Se ainda não existir, importa uma cópia do perfil instalado da 1.x. A desinstalação mantém os perfis. Para voltar, desinstale a beta e reinstale a 1.7.1. Alterações feitas na beta ficam no perfil da 2.0.

O código está em `crates/cm-core/src/update.rs` (regras, testadas) e `crates/cm-platform/src/update.rs`
(rede e disco). O app olha as releases de `lippdev/consolemode` e só considera uma release que tenha
**tudo** isto:

| Regra | Valor |
|-------|-------|
| Tag | `v2.X.Y-alpha.N` (também aceita `-beta.N`, `-rc.N`): sempre `v` + semver, **major 2** e com sufixo de pré-lançamento |
| Pré-lançamento | a release precisa estar marcada como **pre-release** e não pode ser rascunho |
| Instalador | O da instalação em uso, conforme os nomes acima |
| Checksum | O arquivo .sha256 correspondente |
| Origem | os dois assets vêm de `https://github.com/lippdev/consolemode/releases/download/...` |

- Tags `v1.*` (e qualquer outra que não seja `v2.*`) **nunca** são consideradas: a 2.0 não oferece a 1.7.
- A versão em execução (`CARGO_PKG_VERSION`) é comparada por semver com a tag: só uma versão maior é oferecida
  (`2.0.0-alpha.1` < `2.0.0-alpha.10` < `2.0.0-beta.1`).
- O arquivo `.sha256` tem o formato do `sha256sum`: `<64 hex>  ConsoleMode2Alpha-Setup-x64.exe`. Se o GitHub
  também publicar o `digest` (`sha256:...`) do asset, os dois precisam ser iguais; qualquer divergência
  recusa a atualização.
- O instalador só roda depois que o SHA-256 do arquivo baixado confere. Se não conferir, o arquivo é apagado
  e nada é instalado. Roda com `/SILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS` e o app sai
  em seguida; o instalador reabre o app no fim (instalação silenciosa).
- A rede só é usada quando o usuário aperta **Sistema › Atualizações › Procurar atualização** (e de novo
  para instalar) ou na verificação silenciosa ao abrir o app, se **Procurar atualizações ao abrir** estiver
  ligado (config `checkUpdates`). Se não achar nada, o app não mostra nada.
- A arquitetura está no nome (`x64`). Quando houver ARM64, vira outro par de assets com `arm64`.

## Gerar os arquivos (no PC do dono)

A FSE continua desativada. O pacote inclui o ativador para instalações anteriores.

### Executável e instalador

Precisa de Rust, CMake (o do Visual Studio serve; o script acha sozinho) e, para o instalador,
o [Inno Setup 6](https://jrsoftware.org/isinfo.php) (`winget install JRSoftware.InnoSetup`).

```powershell
.\build\Publish-ConsoleMode2.ps1             # exe + instalador + .sha256
.\build\Publish-ConsoleMode2.ps1 -Target Exe # só o exe
```

O script gera os dois instaladores e seus arquivos SHA-256 em dist\v2. A versão vem do Cargo.toml da raiz.

### Ícone

`crates/cm-app/assets/ConsoleMode2.ico` é o `src/ConsoleMode/Assets/Intro/logo.png` (256×256) convertido
para um `.ico` com 16, 24, 32, 48, 64, 128 e 256 px (Pillow: `Image.open(png).save(ico, sizes=[...])`).

### Notices de terceiros

`docs/v2/THIRD_PARTY_NOTICES.md` tem uma tabela gerada do `cargo metadata`. Depois de mudar dependências:
`.\build\Generate-Notices2.ps1` (e `-Check` para só conferir; o Publish já confere).

## Guardar uma beta como rascunho

1. Em um checkout limpo do commit testado pelo workflow **Console Mode 2 Beta Build**, execute `.\build\Publish-ConsoleMode2.ps1 -Target Installer`. Guarde o SHA do commit junto ao checksum do instalador.
2. Instale o Setup em um PC de teste e siga o checklist de entrega em [../TESTING.md](../TESTING.md).
3. Em **Releases**, crie um rascunho apontando para o SHA exato do commit da build e use como tag proposta
   a versão do `Cargo.toml` com prefixo `v` (por exemplo, `v2.0.0-beta.1`). Marque a opção de pré-lançamento.
4. Anexe os dois instaladores e os dois arquivos .sha256 e salve com
   **Save draft**. O rascunho é visível para quem tem acesso de escrita e fica fora dos atualizadores públicos.

Para consultar o que o atualizador oferece atualmente, rode
`cargo run -p cm-platform --example update_check [versão]`.
