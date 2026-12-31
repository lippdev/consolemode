# ![Console Mode](assets/console-mode-cover.svg)

[English](README.md) · [Português (Brasil)](README.pt-BR.md) · Español · [Deutsch](README.de-DE.md) · [Français](README.fr-FR.md) · [Русский](README.ru-RU.md)

**Juega en la tele y recupera tu escritorio al salir.** Convierte tu PC con Windows en una **consola** con un clic: enfoca la TV, apaga las demás pantallas, cambia el audio y abre la interfaz de tus juegos. Al salir del juego, tu escritorio vuelve solo.

[**↓ Estable 1.7.1**](https://github.com/lippdev/consolemode/releases/tag/v1.7.1)　·　[**Probar la beta 5**](https://github.com/lippdev/consolemode/releases/tag/v2.0.0-beta.5)　·　[Sitio web oficial](https://filipemoreira.dev/console-mode)

![Windows 10 / 11](https://img.shields.io/badge/Windows-10%20%2F%2011-263745?style=flat-square)
[![GitHub Stars](https://img.shields.io/github/stars/lippdev/consolemode?style=flat-square&color=62efbb&label=Stars)](https://github.com/lippdev/consolemode/stargazers)
[![AGPL-3.0](https://img.shields.io/badge/License-AGPL--3.0-263745?style=flat-square)](LICENSE)
[![Apoyar el proyecto en Ko-fi](assets/ko-fi-badge.svg)](https://ko-fi.com/lippdev)

[![Console Mode 2.0 · Ver la demostración](assets/console-mode-2-preview.webp)](assets/console-mode-2.mp4?raw=true)

[▶ Ver la demostración · 1:26 · 1440p](assets/console-mode-2.mp4?raw=true)

## Novedades de la beta para Windows

En la beta 5, pulsa **F11** para activar o desactivar la **pantalla completa sin bordes**. También puedes elegir el modo en **Sistema → Apariencia**. La aplicación recuerda tu elección. Esta versión añade japonés, coreano, chino simplificado y tradicional, visitas guiadas y un formulario para enviar comentarios.

Fija juegos recientes de Steam en Inicio, cambia de ventana con la cruceta y elige el audio HDMI del televisor aunque su pantalla esté desactivada en Windows.

> El instalador principal **sustituye a la versión 1.7.1**. Si usas la beta principal de la 2.0, actualiza desde la aplicación. Si instalaste una versión de prueba en paralelo con la 1.7.1, conserva esa instalación para seguir usando ambas.

### Memoria en reposo

En las pruebas de desarrollo, el consumo en reposo bajó de unos 200 MB con C# a 60 MB con Rust y GPUI. Los resultados varían según el equipo.

![Memoria en reposo · C# ≈ 200 MB · Rust + GPUI ≈ 60 MB](assets/idle-ram.svg)

### Planes para Linux

Primero lanzamos la versión para Windows. Queremos probar KDE Plasma con Wayland en CachyOS. Cuéntanos qué pantallas y mandos usas en [#74](https://github.com/lippdev/consolemode/issues/74).

## Descarga

Descarga la última versión estable desde **[la página de releases](https://github.com/lippdev/consolemode/releases/latest)**:

- **`ConsoleMode-Setup-x64.exe`** (recomendado): instalación por usuario, sin permisos de administrador, se actualiza sola.
- **`ConsoleMode-Portable-x64.exe`**: un solo exe que guarda sus datos a su lado.
- O con winget: `winget install lippdev.ConsoleMode`

¿Quieres probar lo que viene antes que nadie? Activa Sistema → Aplicación → "Recibir versiones de prueba (beta)".

Windows 10 u 11, más [Steam](https://store.steampowered.com/) (Big Picture), [Playnite](https://playnite.link/) o la aplicación Xbox. [RTSS](https://www.guru3d.com/files-details/rtss-rivatuner-statistics-server-download.html) es opcional, para el límite de FPS y el contador de FPS.

## Cómo funciona

1. Abre la aplicación y elige la pantalla en la que juegas. Las demás se apagan.
2. Pulsa **Jugar ahora**, o usa el acceso directo de un clic del escritorio. La primera vez en una pantalla nueva, la TV pregunta "¿Ves esta pantalla?" y, si nadie responde, todo vuelve atrás solo.
3. Sal de Big Picture o de Playnite y todo vuelve a su sitio: pantallas, audio y resolución.

¿Prefieres el sofá? Con la aplicación en la bandeja, mantén pulsado tu atajo del mando y empieza desde ahí.

Los atajos del mando los eliges tú: al principio no hay ninguno activado, el recorrido de la primera vez te enseña dónde elegirlos (Sistema → Mando). Un mismo botón no puede servir para dos acciones.

| Atajo del mando | Qué hace | Sugerido |
|---|---|---|
| Mantén tu atajo para **abrir** | Entra en el modo consola desde la bandeja | **Home** (Xbox / PS) |
| Mantén tu atajo del **menú** | Menú sobre el juego: ventanas abiertas, explorador de archivos, volumen, resolución, audio, FPS, HDR, salir | **Select + Y** (Create + △) |
| Mantén tu atajo para **volver al PC** | Volver al PC | **Start + Select** (Options + Create) |

## Funciones

- Oculta las demás pantallas **desconectándolas**, con **pantallas negras** o por **DDC/CI**, todo con las propias API de Windows: no se incluye ninguna herramienta de terceros de pantalla o audio
- **Resolución y frecuencia de actualización** por pantalla, **HDR**, **VRR** y **límite de FPS** (RTSS) mientras juegas
- **Contador de FPS** sobre el juego (RTSS) en una tarjeta de tres tamaños: solo FPS, compacto (uso de CPU, GPU y RAM), detallado (relojes, temperatura y memoria de la GPU) o tu propia disposición
- El audio va a la TV (o a cualquier salida) y vuelve después
- [Enciende la TV y la cambia a la entrada del PC](docs/GUIDE.es-ES.md#control-de-la-tv) (Google TV / Android TV por la red), y puede ejecutar un comando antes de ponerla en reposo al volver al PC
- Oculta los **iconos del escritorio** durante la sesión si activas la opción y recupera su visibilidad anterior al volver al PC
- Abre **Steam Big Picture**, **Playnite a pantalla completa** o el **modo Xbox**, y envía Steam a la bandeja al volver al PC
- **Menú de la sesión** sobre el juego: cambia o cierra las ventanas abiertas, ajusta volumen, resolución, audio, FPS y HDR, oculta el puntero del ratón o muévelo con el mando, y explora tus archivos con [ControlFS](https://github.com/nextestudios/ControlFS) y la web con [JoyChromium](https://github.com/lippdev/joychromium)
- Una interfaz al estilo de las consolas, hecha para la TV, que también funciona con ratón y teclado (pantalla completa, mandos de Xbox y PlayStation, pestañas con LB/RB, un fondo de pantalla propio o tus portadas de Steam de fondo), con un recorrido guiado la primera vez que la abres
- Automatización con los enlaces `consolemode://start` / `stop` / `menu` (Stream Deck, scripts) y una [API de control local](docs/GUIDE.es-ES.md#api-de-control-local)
- Inglés, portugués, español, alemán, francés y ruso

Las novedades de cada versión están en el [CHANGELOG.en-US.md](CHANGELOG.en-US.md) (en inglés).

## Más

- [Guía](docs/GUIDE.es-ES.md): modos y restauración, API de control, HDR/VRR/FPS, solución de problemas
- **Comentarios:** el botón junto a Ajustes en la aplicación, o [este formulario](https://github.com/lippdev/consolemode/issues/new?template=feedback.yml). Una ⭐ ayuda a que otros jugadores de sofá encuentren el proyecto.
- Las versiones todavía no están firmadas digitalmente, así que Windows SmartScreen o un antivirus pueden avisar al descargarlas; todo el código fuente está aquí.
- ¿Quieres ayudar a traducir? Consulta [docs/TRANSLATING.md](docs/TRANSLATING.md).

[GNU Affero General Public License v3.0 only](LICENSE) · [Avisos de terceros](THIRD_PARTY_NOTICES.md) · [Política de firma de código](docs/CODE_SIGNING.md)

*Esta página es una traducción del README en inglés. Si algo no coincide, la versión en inglés es la vigente.*

## Apoya el proyecto

Console Mode es gratuito. Si ahora te resulta más fácil jugar en la tele y te apetece invitarme a un café, visita [ko-fi.com/lippdev](https://ko-fi.com/lippdev). Tu apoyo me ayuda a pagar las herramientas de IA que uso para desarrollar la aplicación.

[![Código QR para apoyar el proyecto en Ko-fi](assets/ko-fi-qr.svg)](https://ko-fi.com/lippdev)

## Historial de estrellas

[![Historial de estrellas](https://api.star-history.com/svg?repos=lippdev/consolemode&type=Date)](https://www.star-history.com/#lippdev/consolemode&Date)
