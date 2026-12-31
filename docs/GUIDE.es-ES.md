# Guía de Console Mode

Detalles que no caben en el [README](../README.es-ES.md).

[English](GUIDE.md) · [Português (Brasil)](GUIDE.pt-BR.md) · Español · [Deutsch](GUIDE.de-DE.md) · [Français](GUIDE.fr-FR.md) · [Русский](GUIDE.ru-RU.md)

## Modos y restauración

| Modo | Al salir |
|------|---------|
| **Steam Big Picture** | Restauración automática (la aplicación sigue en la bandeja) |
| **Playnite a pantalla completa** | Restauración automática (la aplicación sigue en la bandeja) |
| **Modo Xbox** | Manual: usa *Restaurar ahora*, el menú de la bandeja o vuelve a abrir la ventana |
| **Aplicación personalizada** | Restauración automática cuando se cierra la aplicación (o el proceso que elegiste vigilar) |

Si la aplicación se cierra o el PC se apaga en medio de una sesión, la próxima vez que Console Mode se abra (también al iniciar sesión en Windows, si arranca con Windows) restaura todo lo que la sesión cambió: pantallas, audio, RTSS, iconos del escritorio y el puntero, y lo avisa.

También puedes restaurar en cualquier momento desde la bandeja (*Restaurar pantallas* / *Mostrar ventana*). Con las pantallas negras, **ESC** quita las cortinas.

El menú de la sesión tiene dos salidas. **Volver al PC** termina la sesión y devuelve pantallas, resolución, HDR, audio y límite de FPS a como estaban; la aplicación sigue en la bandeja. **Salir de Console Mode** hace lo mismo y además cierra la aplicación, así que los atajos del mando dejan de funcionar hasta que la vuelvas a abrir. La primera vez que se abre el menú, ofrece un recorrido que explica cada opción; para verlo más tarde, pulsa **Y** (△ en PlayStation) o **F1** en el menú, o usa **Sistema → Aplicación → Recorrido del menú de sesión**.

El menú también funciona **fuera del modo consola**, para usar el PC desde el sofá sin iniciar nada: con Console Mode abierto (aunque sea solo en la bandeja), el atajo del menú, el icono de la bandeja o `consolemode://menu` lo abren en la pantalla de juego, si está encendida, o en la principal. Ahí puedes cambiar de ventana, ajustar el volumen, la resolución, la salida de audio y el HDR, abrir ControlFS y JoyChromium, ocultar el cursor y mover el ratón con el mando. Lo que cambies queda así hasta que lo cambies de nuevo, porque no hay sesión que deshacer; el límite y el contador de FPS solo aparecen en una sesión. Si el atajo molesta en algún juego, desactiva **Sistema → Mando → Menú de la sesión fuera del modo consola** (la bandeja sigue abriendo el menú).

El **atajo de la vista de tareas** hace desde el mando lo que hace Win + Tab: abre la vista de tareas de Windows con todas las ventanas abiertas, dentro o fuera de una sesión. Con ella abierta, la cruceta o el joystick izquierdo eligen la ventana (mantener repite), **A** la abre y **B** cierra la vista; el atajo otra vez también la cierra. Viene activado con **Select + X**; cámbialo o desactívalo en **Sistema → Mando → Atajo del mando para la vista de tareas** (el botón Xbox solo también sirve, mantenido, si no es el atajo para abrir Console Mode). Las tres primeras veces, un aviso muestra los botones antes de que se abra la vista, porque nada aparece encima de ella. Con un mando de Xbox, la selección la mueve el propio Windows; con uno de PlayStation, que Windows no entiende ahí, lo hace Console Mode (desactiva **Moverse por la vista de tareas con un mando de PlayStation** si usas DS4Windows o Steam Input y los movimientos se repiten).

## La interfaz

**En la versión estable**, Console Mode tiene una sola interfaz, hecha como la de una consola: ocupa toda la pantalla y funciona con un mando de Xbox o PlayStation, el ratón o el teclado (haz clic en una pestaña o usa Re Pág / Av Pág; Intro y Esc hacen de A y B). La primera vez que la abres, un recorrido guiado pasa por las pestañas, los lanzadores, el botón de jugar, las pantallas, los ajustes rápidos y los atajos del mando; cada parada avanza sola cuando ha habido tiempo de leerla (la barra bajo la tarjeta muestra cuánto falta), **A** avanza al momento y **B** lo salta. Para volver a verlo: **Sistema → Aplicación → Tutorial**. Mientras carga, la aplicación muestra una apertura con el logotipo y un sonido de entrada; cualquier botón la salta, de vez en cuando, por sorpresa, es una inspirada en la Xbox 360 o en la PS4, con el sonido de la consola; **Sistema → Aplicación** elige un estilo (lo que acaba con las sorpresas), la muestra al momento y desactiva la apertura o solo su sonido.

En **Sistema → Mando**, elige el diseño de botones: **Automático**, **Xbox** o **PlayStation**. La vista previa y las etiquetas de los atajos siguen esa elección, que se guarda al cerrar la aplicación. Esto solo cambia los símbolos que se muestran; las entradas del mando mantienen su asignación.

La pestaña **Sistema** reúne todos los ajustes, incluidos los atajos del mando, Playnite, el FPS personalizado, el diseño del contador de FPS, los argumentos de la aplicación personalizada, el informe de diagnóstico y la carpeta de datos. Los valores se mantienen al reiniciar la aplicación.

Abre la acción del atajo que quieras configurar, elige **Definir** o **Cambiar**, mantén la combinación deseada en un mando y suelta los botones. **Quitar** desactiva ese atajo. Durante la captura, los botones del mando no navegan por la interfaz; usa **Cancelar** o **Esc** para detener la captura. Fuera de la captura, **B** sale del editor. Los campos de dirección y de FPS personalizado aceptan el teclado.

Al volver de Big Picture, **Enviar Steam a la bandeja al volver al PC** cierra la ventana del cliente y deja Steam en marcha. Con la opción desactivada, el cliente de escritorio se queda abierto. Las ventanas de Steam no se tocan si hay un juego en marcha o si no se puede comprobar su estado.

Cambiar la pantalla principal puede hacer que Windows reordene los iconos del escritorio. **Devolver los iconos del escritorio a su sitio** (activado por defecto) guarda su posición antes de la sesión y los vuelve a colocar después de restaurar el escritorio. No hace nada si **Organizar iconos automáticamente** está activado en el escritorio, porque entonces Windows los coloca por sí mismo.

**Apartar el puntero del ratón** (activado por defecto): cuando el iniciador aparece en la TV, el puntero va a la esquina inferior derecha de la pantalla de juego, y otra vez unos segundos después, porque Steam lo vuelve a centrar al abrir Big Picture. Al volver al PC, vuelve a donde estaba. Ocultar el puntero del todo sigue siendo una opción del menú de la sesión.

**Despertar el PC con el mando** permite que el adaptador inalámbrico Xbox, el Bluetooth o un mando con cable despierten el PC de la suspensión con el botón central del mando. **Activar** pide permiso de administrador a Windows y marca *Permitir que este dispositivo reactive el equipo* en esos dispositivos. No despierta un PC apagado o en hibernación, y algunos PC cortan la energía del Bluetooth al suspender. Junto con **Entrar al conectar un mando**, el PC despierta directamente en modo consola.

Los **perfiles por juego** dan a cada juego de Steam su propia resolución, HDR, límite de FPS y salida de audio. Con el juego en marcha, abre el menú de la sesión y elige **Perfil del juego → Guardar los ajustes actuales para…**: se guarda lo que usa la pantalla de juego en ese momento. La próxima vez que ese juego se abra durante una sesión, Console Mode aplica el perfil y, cuando el juego se cierra, la pantalla vuelve a estar como antes. El juego se detecta a través de Steam, tanto si se abre desde Big Picture como desde Playnite o la aplicación Xbox. Los perfiles guardados aparecen en Sistema → Al entrar en modo consola → **Perfiles por juego**, donde puedes borrarlos.

## Recorridos, idiomas y comentarios en la beta de Windows

En **Sistema → Idioma** puedes cambiar al instante entre diez idiomas, incluidos 日本語, 한국어, 简体中文 y 繁體中文. Cada variante del chino tiene su propia traducción. Al actualizar se conserva el idioma de tu perfil.

**Primer inicio.** Descubre la aplicación a tu ritmo en nueve pasos. Pulsa **A** o Intro para avanzar, **LB** o la flecha izquierda para volver y **B** o Esc para saltarte el recorrido. Para repetirlo, selecciona **Bienvenida** en Inicio y pulsa **Y**.

**Si vienes de una beta anterior.** El recorrido presenta siete novedades y correcciones. Usa la cruceta o **LB/RB** para desplazarte. Con **X** puedes alternar entre el recorrido y el resumen ilustrado. Durante el recorrido, **Y** te lleva a la opción sin modificarla. Para repetirlo, abre **Sistema → Actualizaciones → Ver las novedades** y elige **Visita guiada**.

En **Sistema → Apariencia → Ventana y tema → Modo de visualización**, elige **En ventana**, **Ventana maximizada** o **Pantalla completa sin bordes**. Console Mode guarda tu elección en el perfil. **F11** alterna entre la pantalla completa y el modo anterior sin cambiar la pantalla de juego ni su resolución.

En **Sistema → Comentarios y apoyo** puedes informar de un problema, sugerir una mejora o darle una estrella al proyecto.

La invitación de Ko-fi aparece una sola vez por perfil, justo después de la animación de inicio y antes del recorrido o de las novedades. También la verás si ya usabas una beta. Pulsa **A** o **B** para continuar sin abrir el navegador. Si quieres apoyar el proyecto, escanea el código QR o pulsa **X**. La invitación no se repite al volver a ver el recorrido ni al actualizar la aplicación.

En **Apoya el proyecto**, selecciona **Apoyar en Ko-fi** para abrir [la página de lippdev](https://ko-fi.com/lippdev) en el navegador. La aportación es voluntaria.

Elige uno de los 12 problemas más habituales, escribe una descripción o haz ambas cosas. Con el mando puedes elegir un problema y pulsar **A** para continuar sin teclado. Para **Otro problema** y las sugerencias, escribe un mensaje de hasta 2000 caracteres. Pulsa **Intro** para cambiar de línea y **Tab** para avanzar. Si el texto no cabe en el enlace, elige **Copiar texto y continuar** y pégalo en el borrador de GitHub.

El borrador muestra la versión de la aplicación, la compilación de Windows si está disponible, la arquitectura del procesador y el idioma. **Incluir eventos recientes** empieza desactivado en cada informe de problema. Al activarlo se añaden automáticamente hasta cinco códigos de evento con su hora, sin rutas, enlaces ni nombres de dispositivos.

Revisa los datos antes de continuar en GitHub. Allí puedes editar o descartar el borrador. Si lo publicas, cualquiera podrá verlo. **Sistema → Acerca de → Exportar diagnóstico** copia y guarda en tu PC un informe más detallado. Revisa el archivo antes de compartirlo.

## Automatización de la sesión

Con el proyector encendido, elige la pantalla de juego en **Sesión → Pantallas**. En **Sistema → TV → Automatización**, indica una URL de webhook (POST HTTP) o la ruta completa de un archivo local de confianza (`.cmd`, `.bat`, `.ps1`, `.exe`) para el inicio y la salida. Los botones de prueba ejecutan las acciones de inmediato. Guarda un campo vacío para desactivarlo.

La espera adicional viene desactivada. Windows dispone de hasta 120 segundos para detectar la pantalla y aplicar la resolución y la frecuencia elegidas. Si el controlador rechaza el modo, Console Mode lo vuelve a intentar antes de apagar las demás pantallas. Pulsa **B** o **Esc** para cancelar. La acción de salida solo se ejecuta tras restaurar el escritorio correctamente.

Con **Cerrar también el iniciador**, al finalizar la sesión Console Mode solicita el cierre de la ventana de Playnite a pantalla completa que abrió. Si Playnite ya estaba abierto, permanece abierto.

Si Windows no confirma la restauración de las pantallas pero hay una pantalla principal activa, comprueba la disposición. Console Mode guarda `session-recovery-*.json` junto a la copia `.ccd` original en la carpeta de datos. Puedes iniciar otra sesión sin borrar archivos.

**En la próxima versión preliminar.** Abre el menú de tres puntos de Steam, Playnite o una aplicación personalizada y elige **Usar como iniciador predeterminado**. WakeOn, el acceso directo 1 Click y `consolemode://start` respetan esta elección. Abrir otra aplicación manualmente conserva tu elección. Si eliminas la aplicación predeterminada, elige otra.

En **Sesión → Al terminar**, activa **Minimizar a la bandeja al terminar la sesión** para volver al escritorio tras una restauración correcta. La opción viene desactivada. Si también falla la restauración del audio, HDR o VRR, el registro de recuperación sigue activo. Revisa los dispositivos y vuelve a abrir Console Mode antes de iniciar otra sesión.

## API de control local

La instalación principal admite la API original. La instalación paralela solo usa `ConsoleMode2Alpha.Control`. Mientras `start` espera, puedes enviar `status` o `stop` por otra conexión.

Los enlaces `consolemode://` se lanzan sin esperar respuesta. Las herramientas que necesitan una respuesta (un agente de control remoto que funciona como servicio de Windows, un plugin de Stream Deck que muestra si el modo consola está activo) pueden usar la canalización con nombre (named pipe) `\\.\pipe\ConsoleMode.Control` mientras la aplicación está abierta: envía una línea JSON y recibe otra.

```
→ {"cmd":"status"}          // or "start", "stop", "show"
← {"ok":true,"active":true,"restoring":false,"mode":"xboxMode","version":"1.5.0"}
```

`start`, `stop` y `show` hacen exactamente lo mismo que el enlace `consolemode://` correspondiente y responden cuando la aplicación termina (`ok:false` con un `error` si el modo consola no se inició o la restauración no terminó). `status` solo lee. Solo pueden conectarse el usuario que ha iniciado sesión y LocalSystem; nada se expone a la red.

## Extras opcionales

### HDR

Activa el HDR en la pantalla de juego mientras el modo consola está activo. Se vuelve a desactivar (o a su estado anterior) al salir.

### VRR

Console Mode puede activar o desactivar el ajuste de optimización de VRR de Windows. Para mejores resultados, activa también VRR / G-SYNC / FreeSync en el **panel de control de la GPU** (NVIDIA o AMD).

### Límite de FPS (RTSS)

Limita la tasa de fotogramas global mientras el modo consola está en marcha (útil en una TV de 60 Hz). Requiere RTSS instalado y en ejecución. El límite anterior se restaura al salir.

## Limitaciones

- Las configuraciones con varios monitores varían; en algunos equipos la restauración puede necesitar un segundo intento desde la bandeja
- El modo Xbox no detecta cuándo termina la pantalla completa: restaura a mano
- El límite de FPS es global (limitación de RTSS), no por pantalla
- La versión WinUI 3 de momento requiere Windows para compilar (`net8.0-windows`)

## Solución de problemas

### La disposición del escritorio no se restauró

Abre el menú de la bandeja y elige **Restaurar pantallas**. Si la disposición sigue sin estar bien, vuelve a elegir **Restaurar pantallas** cuando Windows termine de aplicar el cambio de monitores. También puedes volver a abrir la ventana desde la bandeja y restaurar a mano.

### El audio se quedó en la salida anterior

Comprueba que la salida de destino está conectada y disponible en Windows antes de iniciar el modo consola. Con salidas HDMI o de TV, puede que haga falta volver a conectar el cable e iniciar el modo de nuevo.

### El mando aparece pero no hace nada (DualSense / DualShock)

Abre **Sistema → Acceso directo, ayuda y datos → Probar mando**: muestra en directo lo que Windows recibe de cada mando. Si la lectura sigue vacía mientras pulsas botones, lo más probable es que Steam esté capturando el mando (Steam abierto con la compatibilidad con PlayStation de Steam Input activada lo convierte en teclado y ratón en el escritorio). Cierra Steam, o desactiva la compatibilidad con PlayStation en Steam Input, y vuelve a probar. Si la lectura sigue sin mostrar nada, usa **Copiar diagnóstico** y pégalo en el formulario de comentarios.

### El HDR o el VRR no cambiaron

Confirma que la pantalla de juego admite la función y que el HDR está activado en Windows. Para el VRR, activa también G-SYNC o FreeSync en el panel de control de la GPU cuando corresponda.

## Compilar desde el código fuente (Windows)

Esta sección solo está en inglés: [GUIDE.md#build-from-source-windows](GUIDE.md#build-from-source-windows).

*Esta página es una traducción de la guía en inglés. Si algo no coincide, la versión en inglés es la vigente.*
