---
title: Uso
layout: default
parent: Inicio
nav_order: 2
---

# Uso
{: .no_toc }

## Contenido
{: .no_toc .text-delta }

1. TOC
{:toc}

---

## La ventana

La ventana muestra sus dispositivos y permite elegir sus códecs y ajustes. Inicie **BlueCaster** desde el menú Inicio o ejecute `bluecaster.exe`.

- El menú de la izquierda lleva a las pantallas que se describen a continuación: Inicio, Códecs, Dispositivos de audio, Adaptador, Diagnóstico, Configuración y Acerca de.
- El modo de desarrollador añade **Desarrollador**, y también **Mezclador de volumen** cuando el mezclador está activado allí.
- Si la ventana es estrecha, el menú muestra solo iconos.

{: .note }
Cerrar la ventana no detiene la transmisión. La ventana es solo una vista de `bluecaster-core.exe`, que sigue ejecutándose en segundo plano (consulte [Bandeja y panel desplegable](#tray)).

### Inicio

Inicio muestra una tarjeta por cada dispositivo de audio guardado, una junto a otra, con su estado y su batería. La tarjeta del dispositivo conectado añade los controles que necesita mientras escucha.

- **Conectar** / **Desconectar** bajo cada tarjeta. Solo puede haber un dispositivo conectado a la vez: **Conectar** en otro dispositivo desconecta el actual y conecta el nuevo.
- **Volumen**: el volumen de los auriculares (consulte [Volumen](#volume)).
  - Haga clic en el altavoz para silenciar (BlueCaster envía silencio) y vuelva a hacer clic para quitar el silencio.
  - En las tarjetas de los demás dispositivos, el control deslizante aparece desactivado.
- **Códec**: la tarjeta del dispositivo conectado muestra el códec en uso, en forma de lista, y su tasa de bits.
  - Use la lista para cambiar de códec rápidamente, por ejemplo entre uno para juegos y otro para música. La lista contiene los códecs que admite el dispositivo, solo por su nombre, como en [Códecs](#codecs).
  - La lista muestra el códec en uso, también con la selección automática activada.
  - Al elegir un códec se desactiva la selección automática. Puede volver a activarla en Códecs.
  - La elección se aplica al instante: el dispositivo se reconecta con el nuevo códec. Como en Códecs, la siguiente elección espera a que el dispositivo termine de reconectarse.
  - Si se usa un códec distinto del que eligió, la línea del códec indica brevemente el motivo, p. ej. **aptX Adaptive (Opus no compatible)** (o *en uso*). Pasados unos segundos solo queda una marca de advertencia (pase el puntero por encima para ver el motivo), y la línea de estado indica simplemente **Conectado**.
- **Calidad del enlace**: un pequeño gráfico en la tarjeta del dispositivo conectado mientras transmite.
- **Origen de salida**: se elige en **Dispositivos de audio**. Si ese origen es una aplicación que aún no se está ejecutando, la tarjeta lo indica.
- **AirPods** (experimental; solo en el modo de desarrollador hasta probarlo con AirPods reales):
  - La tarjeta muestra la batería de cada auricular y del estuche.
  - **Control de ruido** ofrece los modos que tiene su modelo: **Desactivado**, **Cancelación de ruido**, **Modo Ambiente**, **Adaptativo**.
  - BlueCaster obtiene estos datos de los AirPods por su propio canal de control, unos segundos después de que empiece la transmisión.
- **Errores**: muestran su causa y, cuando existe, un botón que soluciona el problema (**Reemplazar por el controlador WinUSB**, **Abrir página de descarga**, **Reiniciar Bluetooth**, **Reintentar**, **Códecs**, **Dispositivos de audio**, ...).
- **Avisos** encima de las tarjetas, visibles hasta que los cierre:
  - una advertencia si hay otro adaptador Bluetooth activo en Windows
  - un aviso cuando unos auriculares OPPO han activado Hi-Res (consulte [OPPO Hi-Res](#oppo-hi-res))

La barra lateral muestra la misma información de todos los dispositivos en todas las pantallas. El panel desplegable de la bandeja la muestra del dispositivo conectado.

### Códecs {#codecs}

Códecs define qué códec usa cada dispositivo y cómo. Los valores predeterminados ofrecen el mejor sonido: a la mayoría de los dispositivos les basta con **Automático**.

#### Tarjetas de códec {#codec-cards}

- Cada dispositivo de audio guardado tiene su propia sección. La encabezan un punto (verde mientras el dispositivo está conectado), el nombre del dispositivo y sus etiquetas **Emparejado** / **Audio**. La dirección se ve en **Dispositivos de audio**.
- Debajo están las tarjetas de códec del dispositivo, de mayor a menor calidad de sonido, salvo que cambie el orden.
- Cada tarjeta tiene tres barras: calidad de sonido, baja latencia y estabilidad.
- Cada tarjeta indica si el dispositivo ofreció el códec en su última conexión: **Compatible** (marca verde) o **No compatible** (marca roja).
- **Mostrar solo los códecs compatibles** (activado de forma predeterminada) oculta los códecs que el dispositivo no ofreció. Así, todas las tarjetas visibles son compatibles y ninguna lleva la etiqueta **Compatible**. Desactive el interruptor para ver tanto los códecs compatibles como los no compatibles.
- Con el interruptor activado, un dispositivo que nunca se ha conectado (por ejemplo, uno importado de Windows) muestra solo la tarjeta **SBC**, que tienen todos los dispositivos de audio Bluetooth, más el códec que haya elegido para él. Sus demás tarjetas aparecen tras la primera conexión o al desactivar el interruptor.
- Los auriculares Huawei y Honor conservan su tarjeta **LDAC**, marcada como **Sin confirmar**, hasta que anuncian LDAC. Puede que estos auriculares solo anuncien LDAC una vez elegido.
- El modo de baja latencia de aptX Adaptive tiene su propia tarjeta, **aptX Adaptive LL**, junto a **aptX Adaptive**. La selección automática nunca la elige.
- Un dispositivo LE Audio (experimental) tiene dos tarjetas, **LC3** y **LC3 LL** (consulte [LE Audio](#le-audio)). Igual que en los códecs de llamada, su **...** muestra los mismos campos que los demás códecs, pero en solo lectura.

#### Selección automática {#auto-select}

**Seleccionar automáticamente el códec compatible de mayor calidad** es un único ajuste para todos los dispositivos, en la parte superior de la página. Está activado de forma predeterminada.

- Cada dispositivo usa el códec de mayor calidad que admite, en este orden: LHDC V5 > LDAC > aptX Adaptive > Opus > aptX HD > aptX > aptX LL > AAC > SBC XQ > SBC.
- La selección automática usa los ajustes predeterminados, igual que **Automático** en los ajustes de un códec: calidad alta, 24 bits si el códec los admite y 48 kHz.
- Si el dispositivo no tiene 48 kHz, la selección automática usa otra frecuencia que anuncie el dispositivo, primero 44,1 kHz. BlueCaster remuestrea el audio desde la frecuencia de Windows.
- Las tarjetas son de solo lectura, salvo su orden (consulte [Orden de los códecs](#codec-order)). La selección automática toma la primera tarjeta que admite el dispositivo.
- El códec en uso, o el que elegirá la selección automática, aparece resaltado.
- Al hacer clic en una tarjeta o en su **...**, BlueCaster pregunta si desea desactivar la selección automática (**Desactivar la selección automática** / **Cancelar**). Una vez desactivada, se elige la tarjeta en la que hizo clic, y su **...** abre los ajustes de ese códec.
- Desactive la selección automática para elegir usted mismo el códec y los ajustes de cada dispositivo. Un dispositivo sin códec elegido conserva el de la selección automática.
- Mientras la selección automática está activada, BlueCaster conserva el códec elegido de cada dispositivo para más adelante.

#### Elegir un códec {#choosing-a-codec}

Con la selección automática desactivada, haga clic en una tarjeta para elegir el códec de ese dispositivo.

- La elección se guarda al instante, y un dispositivo que está transmitiendo se reconecta con el nuevo códec.
- Las tarjetas, y las listas de códecs de Inicio y del panel desplegable de la bandeja, esperan a que el dispositivo termine de reconectarse antes de aceptar otra elección. Así, varios clics seguidos no interrumpen una conexión que aún se está estableciendo.
- Cambiar de códec no muestra ninguna notificación de conexión. Conectar un dispositivo, sí.
- También puede elegir una tarjeta que el dispositivo no admite (visible con **Mostrar solo los códecs compatibles** desactivado). BlueCaster pide ese códec al dispositivo de todos modos.
- Si el dispositivo lo rechaza, la conexión se detiene con un error que lo indica. Elija otra tarjeta o active la selección automática.
- Siempre que el códec detiene una conexión, Inicio, la barra lateral, el panel desplegable de la bandeja y la información sobre herramientas del icono de la bandeja indican la causa en pocas palabras, p. ej. *LDAC no compatible*. La causa puede ser que el dispositivo no admita el códec, lo rechace o lo use para otra fuente.
- Si elige otra tarjeta u otros ajustes para ese dispositivo, o activa la selección automática, el dispositivo se reconecta.
- Si eligió un códec que el dispositivo ofrecía y después el dispositivo deja de ofrecerlo (por ejemplo, porque los auriculares cambiaron a otro códec), BlueCaster pasa a la primera tarjeta del orden del dispositivo que este admita. Es el mejor códec compatible, salvo que haya cambiado el orden (consulte [El códec seleccionado no está disponible](#codec-fallback)).

#### Orden de los códecs {#codec-order}

- Arrastre las tarjetas de un dispositivo para ordenar sus códecs a su gusto. El cursor muestra una mano mientras mantiene pulsado el botón del mouse.
- Con la selección automática desactivada, también puede pulsar Alt y una tecla de flecha sobre una tarjeta.
- Cada dispositivo conserva su propio orden.
- BlueCaster usa la primera tarjeta compatible para la selección automática, para un dispositivo sin códec elegido y en lugar de un códec elegido que el dispositivo no admite.
- FastStream y Opus 05 solo se usan si los elige, estén donde estén. Opus 05 es la tarjeta **Opus (PipeWire)**, que solo aparece en el modo de desarrollador. Sin el modo de desarrollador, Opus 05 no se usa aunque esté elegido.
- **Restablecer el orden de los códecs** vuelve al orden predeterminado. El botón solo aparece mientras las tarjetas visibles no están en el orden predeterminado. Si las vuelve a colocar a mano, el orden también se restablece.
- Si el nuevo orden afecta al códec con el que transmite un dispositivo, el dispositivo se reconecta.

#### Ajustes de cada códec {#codec-settings}

**...** en una tarjeta abre los ajustes de ese códec. La selección automática nunca los usa.

- Los cambios se aplican al instante.
- Para el códec en uso, el cambio se guarda y el dispositivo se reconecta con el nuevo ajuste. Dos cambios no necesitan reconexión: el **Bitpool**, que cambia mientras escucha, y el interruptor de abajo cuando la transmisión se establecería igual en ambos casos.
- Para otro códec, el cambio se guarda hasta que elija ese códec.
- Cada códec conserva sus propios ajustes, también aptX Adaptive y aptX Adaptive LL por separado. Si cambia a otro códec y vuelve, se recuperan.
- Solo se ofrecen las opciones que admite el códec y que el dispositivo anunció en su última conexión.
- **Mostrar solo opciones que admite *dispositivo***, en la parte superior, está activado de forma predeterminada y aparece cuando el dispositivo ha anunciado sus opciones. Desactívelo para ver todo lo que ofrece el códec, como una frecuencia de muestreo, profundidad de bits, calidad o bitpool que el dispositivo no anunció (marcados *(no compatible)*).
- El dispositivo puede rechazar esas opciones adicionales. Entonces la conexión se detiene con un error que lo indica.
- Al volver a activar el interruptor, todo lo que el dispositivo no anunció vuelve a Automático.

Los ajustes:

**Calidad**

| Códec | Calidad |
|:------|:--------|
| LDAC | **Alta** / **Media** / **Baja** (990 / 660 / 330 kbps) |
| LHDC V5 | **Alta** / **Media-alta** / **Media** / **Baja** (1000 / 900 / 500 / 400 kbps, los cuatro niveles de Android). Atenuada mientras el ABR de LHDC V5 está activado: ABR se mantiene en 400 kbps o menos |
| aptX Adaptive | **Alta**. El modo de baja latencia tiene su propia tarjeta, **aptX Adaptive LL**: 265 kbps, 48 kHz, sin ABR (consulte [aptX Adaptive](#aptx-adaptive)) |
| AAC, Opus, Opus 05, SBC, SBC XQ | Un solo nivel, **Alta**, que se muestra pero no se elige: la tasa de bits más alta que acepta el dispositivo. ABR o VBR, si están disponibles, la siguen variando. SBC y SBC XQ muestran la tasa de bits que resulta de su bitpool y de la estructura de las tramas |
| aptX, aptX HD, aptX LL, FastStream | Una tasa de bits fija, determinada por el códec |

Las tasas de bits de AAC y LHDC V5 no superan el máximo que anuncia el dispositivo.

**Tasa de bits adaptativa (ABR)**

- Para LDAC, LHDC V5, aptX Adaptive, SBC y SBC XQ (consulte [ABR](#abr)).
- AAC tiene **VBR** en su lugar.

**Baja latencia** (LHDC V5, en dispositivos que la anuncian)

- El sonido llega antes a los auriculares.
- Con ABR desactivado, la tasa de bits baja mientras la conexión no da abasto (1000, 900 y después 500 kbps). La tasa de bits vuelve a subir tras un minuto sin problemas.
- Los paquetes se descartan tras 100 ms en la cola de envío en lugar de 350 ms. Así, una conexión débil provoca un corte breve en vez de un retardo duradero.

**Frecuencia de muestreo**

- Automático es 48 kHz o, si el dispositivo no tiene 48 kHz, otra frecuencia que anuncie el dispositivo (primero 44,1 kHz).
- Automático muestra la frecuencia resultante, p. ej. *Automático (48000 Hz)*.
- Automático nunca elige 96 kHz: 96 kHz añade latencia y es menos compatible, sin una mejora audible (Windows mezcla a 48 kHz). Si quiere usar 96 kHz, elíjalo aquí.
- Solo se ofrecen las frecuencias que anuncia el dispositivo. LHDC V5 no tiene 88,2 kHz. aptX Adaptive solo ofrece 96 kHz a un dispositivo que lo anuncie (consulte [aptX Adaptive](#aptx-adaptive)).
- Un dispositivo que anuncia una sola frecuencia muestra esa frecuencia, sin Automático.

**Profundidad de bits**

| Códec | Profundidad de bits |
|:------|:--------------------|
| LDAC, LHDC V5 | 16 o 24 bits, según lo que anuncie el dispositivo. Automático: 24 bits (para LHDC V5, solo si el dispositivo los anuncia) |
| aptX HD, aptX Adaptive | 24 bits |
| Los demás | 16 bits |

Los 24 bits de LDAC llegan al codificador como muestras de 32 bits, igual que con la opción de 32 bits de Android. La profundidad de bits no forma parte de la configuración de LDAC, así que los auriculares reciben el mismo flujo en ambos casos.

**Bitpool** (SBC, SBC XQ)

- Un control deslizante con dos tiradores define el bitpool mínimo y el máximo, dentro del rango que anuncia el dispositivo.
- El máximo es el bitpool en uso.
- El mínimo es el bitpool más bajo que se usa: el extremo inferior del rango con el que se establece la conexión y el límite hasta el que puede bajar ABR.
- **Automático** restablece ambos: el máximo según la calidad y el mínimo según el dispositivo y ABR.
- La línea de debajo muestra el modo de canal, que es fijo para cada códec: joint stereo para SBC y canal dual para SBC XQ.
- El bitpool de SBC XQ llega hasta 47 a 44,1 kHz y hasta 43 a 48 kHz, o hasta 53 con **Mostrar solo opciones que admite *dispositivo*** desactivado.

**Estructura de las tramas** (SBC y SBC XQ, solo en el modo de desarrollador)

- Define los bloques, las subbandas, la asignación de bits y, para SBC, el modo de canal.
- Automático mantiene 16 bloques, 8 subbandas, Loudness y Joint stereo.
- Si el dispositivo no acepta un valor, BlueCaster usa Automático para ese valor al conectar.
- En un dispositivo Sony que probó un usuario, 12 bloques distorsionan el sonido y pueden provocar una desconexión. La salida del codificador se decodifica correctamente, y los demás números de bloques suenan bien.
- Sus elecciones quedan guardadas, pero no se usan mientras el modo de desarrollador está desactivado.

#### OPPO Hi-Res {#oppo-hi-res}

Los auriculares OPPO pueden transmitir LHDC V5 a una tasa de bits más alta una vez activado Hi-Res.

- Cuando se transmite con LHDC V5 a unos auriculares OPPO que anuncian una tasa de bits máxima para LHDC V5, BlueCaster les pide una vez que activen Hi-Res. Esto se aplica tanto si eligió LHDC V5 usted como si lo eligió la selección automática, pero no con la calidad **Baja** ni con ABR.
- Para ello, los auriculares se reconectan una vez, e Inicio le avisa cuando Hi-Res ha elevado su tasa de bits.
- A partir de entonces, Hi-Res sigue activado en los auriculares. Si Hi-Res no elevó la tasa de bits, BlueCaster vuelve a desactivarlo.
- En el modo de desarrollador, **Volver a pedir Hi-Res**, en los ajustes de LHDC V5, olvida lo que anunció el dispositivo y que BlueCaster ya se lo pidió. La siguiente conexión vuelve a pedirlo.

#### Códecs de llamada {#call-codecs}

Mientras el micrófono de un dispositivo clásico está abierto (consulte [Dispositivos de audio](#audio-devices)), las tarjetas muestran los códecs de llamada que puede usar el dispositivo en lugar de sus códecs de música: LC3 (32 kHz), mSBC (16 kHz) y CVSD (8 kHz). El activo aparece seleccionado.

- Con la selección automática activada, el enlace de llamada elige el mejor códec que admiten ambos lados. Al hacer clic en una tarjeta, BlueCaster pregunta si desea desactivar la selección automática.
- Con la selección automática desactivada, haga clic en una tarjeta para elegir el códec de llamada. El micrófono se vuelve a abrir con ese códec o, si los auriculares no lo admiten, con el siguiente inferior.
- **...** muestra los ajustes de los códecs de llamada en solo lectura.
- Mientras la selección automática está activada, se conserva el códec de llamada elegido para más adelante.
- Con **Mostrar solo los códecs compatibles**, se ocultan los códecs que los auriculares no admiten.
- Al cerrarse el micrófono, vuelven las tarjetas de música.

Mientras el micrófono de un dispositivo LE Audio está abierto, aparece una tarjeta **Micrófono** (LC3, mono) después de sus tarjetas de música.

- Con la selección automática desactivada, el **...** de la tarjeta permite elegir la frecuencia de muestreo del micrófono entre las que admiten los auriculares. **Automático** toma la primera. Al cambiar la frecuencia, el dispositivo se reconecta.
- Con la selección automática activada, la tarjeta muestra la frecuencia en uso.

<details markdown="1">
<summary>Archivo de configuración y versiones anteriores</summary>

- BlueCaster guarda una entrada por dispositivo en `profiles.json`: el códec del dispositivo, los ajustes de cada códec y su orden de códecs.
- En ese archivo, la entrada se llama «*dispositivo* | *códec*». La ventana y el menú de la bandeja muestran solo el nombre del dispositivo.
- Si la configuración anterior a la versión 2.0.2 elegía un códec para algún dispositivo, la selección automática empieza desactivada.
- Una calidad guardada por una versión anterior que el códec ya no tiene (Estándar / Móvil de aptX Adaptive, los niveles inferiores de AAC, ...) se carga como Alta.
- Un aptX Adaptive configurado en baja latencia por una versión anterior aparece en la tarjeta **aptX Adaptive LL**.
- Las versiones anteriores permitían crear varios perfiles para un mismo dispositivo. El primer inicio de una versión con la pantalla Códecs conserva el perfil usado más recientemente (o, si no, el primero) e integra en él los demás.
- La integración conserva los ajustes de códec de los demás perfiles (calidad, frecuencia de muestreo, profundidad de bits, ABR, configuración de SBC) para sus códecs. No se conservan sus nombres, orígenes de salida ni tamaños de paquete.
- El `profiles.json` original se guarda una vez como `profiles-before-codecs.json` en la carpeta de configuración.
- El **Orden de la selección automática…** de las versiones preliminares de 2.0.2 (un único orden para todos los dispositivos, en el modo de desarrollador) ya no se usa: ahora cada dispositivo tiene su propio orden.

</details>

### Dispositivos de audio {#audio-devices}

Dispositivos de audio enumera los auriculares y altavoces a los que BlueCaster puede transmitir, cada uno con sus propios ajustes.

#### Añadir un dispositivo {#adding-a-device}

1. Ponga los auriculares en modo de emparejamiento.
2. En **Añadir un dispositivo de audio**, haga clic en **Buscar dispositivos**. BlueCaster busca dispositivos cercanos con el adaptador USB durante 30 segundos y los muestra a medida que responden. Si hay un dispositivo conectado, BlueCaster le pide desconectarlo antes de buscar.
3. Haga clic en **Añadir** junto al dispositivo. BlueCaster guarda el dispositivo y lo conecta.

- **Detener búsqueda** termina la búsqueda.
- Los dispositivos con los que BlueCaster ya se emparejó llevan la etiqueta **Emparejado**.
- Si la búsqueda no encuentra un dispositivo, escriba su dirección en **Manual:** y haga clic en **Añadir**. La dirección se formatea mientras la escribe o la pega: `aa-bb-cc-dd-ee-ff`, `AABBCCDDEEFF` y `AA BB CC DD EE FF` se convierten en `AA:BB:CC:DD:EE:FF`.
- Los auriculares ven el adaptador con el nombre de su equipo seguido de BlueCaster, p. ej. *Taro-PC (BlueCaster)*. Así puede distinguir el adaptador de BlueCaster del Bluetooth de Windows.
- Si Windows emparejó un dispositivo a través de otro adaptador, como el Bluetooth integrado del PC, BlueCaster pregunta antes (**Emparejado en Windows**: quítelo allí o elija **Añadir de todos modos**).
- BlueCaster también pregunta antes por un dispositivo que Windows emparejó a través de este adaptador. La configuración inicial puede importar ese emparejamiento (consulte [Servicios y claves de emparejamiento](#shared-pairing)).
- Puede cambiar el nombre de un dispositivo guardado o quitarlo.

{: .warning }
Al quitar un dispositivo se borran también sus ajustes y su emparejamiento. Tendrá que volver a emparejar el dispositivo para conectarlo.

#### Ajustes del dispositivo {#device-settings}

Cada dispositivo guardado tiene:

| Ajuste | Qué hace |
|:-------|:---------|
| **Origen de salida** | El audio que BlueCaster envía al dispositivo (consulte [Origen de salida](#output-source)) |
| **Usar como salida predeterminada de Windows mientras hay conexión** | Modo de desarrollador, con un dispositivo virtual o un dispositivo de sonido (consulte [Salida predeterminada de Windows mientras hay conexión](#default-output-while-connected)) |
| **Ecualizador** | Un ecualizador paramétrico para el sonido que se envía a este dispositivo (consulte [Ecualizador](#equalizer)) |
| **Origen de entrada** | El micrófono de los auriculares, y **Usar como entrada predeterminada de Windows mientras hay conexión** en el modo de desarrollador (consulte [Origen de entrada](#input-source)) |

#### Origen de salida {#output-source}

- Elija **Predeterminado de Windows**, un dispositivo de salida en **Dispositivos de sonido**, un dispositivo virtual o una aplicación (consulte [Modos de captura](#capture-modes)).
- **Predeterminado de Windows** aparece el primero, aparte, y es el valor predeterminado de un dispositivo nuevo. Esta opción captura la salida predeterminada de Windows (nombrada entre paréntesis), que también puede ser un dispositivo virtual.
- Al lado de la lista se muestra el formato en que Windows mezcla el dispositivo capturado: frecuencia de muestreo y profundidad de bits, en solo lectura.
- El formato se vuelve ámbar cuando el dispositivo transmite en otro formato. Mientras el dispositivo está desconectado, el formato se vuelve ámbar si sus ajustes de códec piden otro. Una línea debajo indica entonces ambos formatos. La transmisión funciona igualmente, con conversión.
- Debajo, una descripción explica lo que hace el origen.

#### Origen de entrada {#input-source}

**Origen de entrada**, en cada dispositivo, envía el micrófono de los auriculares a Windows para llamadas y chat de voz.

- BlueCaster no tiene un controlador de audio propio, así que reproduce el micrófono en un cable de audio virtual como VB-CABLE.
- La lista nombra cada cable por el lado desde el que graban las aplicaciones (*CABLE Output* en VB-CABLE). Elija ese como micrófono en sus aplicaciones.

Junto a la lista, elija un modo:

| Modo | Qué hace |
|:-----|:---------|
| **Desactivado** | El micrófono está desactivado. La lista sigue visible, pero atenuada |
| **Auto** | Abre el micrófono solo mientras una aplicación graba desde él, así que el resto del tiempo la reproducción mantiene su calidad completa |
| **Activado** (modo de desarrollador) | Mantiene el micrófono abierto. Sin el modo de desarrollador, un dispositivo en **Activado** funciona como en **Auto** |

- **Desactivado** y el botón de micrófono de Inicio y del panel desplegable son el mismo ajuste. En un dispositivo en **Auto** o **Activado**, **Desactivado** desactiva el micrófono igual que el botón. BlueCaster recuerda el modo, y el botón lo restaura.
- **Usar como entrada predeterminada de Windows mientras hay conexión** (modo de desarrollador; siempre activado si el modo de desarrollador está desactivado) convierte el lado de grabación del cable (*CABLE Output*) en el micrófono predeterminado de Windows mientras el dispositivo está conectado.
  - Así, las aplicaciones que graban desde el micrófono predeterminado reciben el micrófono de los auriculares, y **Auto** abre el micrófono para ellas.
  - Cuando el dispositivo se desconecta, vuelve el micrófono predeterminado anterior, salvo que haya elegido otro entretanto.

#### Mientras el micrófono está abierto {#microphone-open}

- Un dispositivo Bluetooth clásico reproduce por su conexión de llamada: en mono y con calidad de llamada (CVSD, mSBC o LC3, el mejor que admiten ambos lados).
- Mientras tanto, el códec del dispositivo aparece atenuado. Al cerrarse el micrófono, el dispositivo vuelve a ese códec sin reconectarse.
- Un dispositivo LE Audio sigue reproduciendo LC3 y envía el micrófono a la vez. La reproducción usa entonces la frecuencia de muestreo del micrófono, normalmente 32 kHz.
- Al cambiar el modo, el dispositivo se reconecta. En LE Audio, Auto mantiene el micrófono abierto.
- Algunos auriculares pueden rechazar el micrófono o mostrar una llamada en curso sin que la haya.

Con **Auto** o **Activado** y un dispositivo seleccionado, una línea **Micro:** bajo el códec muestra el micrófono mientras el dispositivo está conectado o conectándose. La línea aparece en la barra lateral, en Inicio y en el panel desplegable:

- Mientras el micrófono está abierto: su códec y su frecuencia, con un punto rojo (*Micro: mSBC 16 kHz*).
- Mientras el micrófono está cerrado: su modo, atenuado.

En Inicio y en el panel desplegable, el botón de micrófono que hay junto a la línea desactiva el micrófono:

- El botón aparece tachado, el micrófono se cierra, un dispositivo clásico vuelve a su códec y **Origen de entrada** muestra **Desactivado**.
- Al hacer clic de nuevo en el botón, el micrófono se activa en su modo anterior, igual que al elegir **Auto** o **Activado** en **Origen de entrada**.
- El botón tiene un borde discontinuo mientras Auto espera a una aplicación.
- El botón muestra un signo de advertencia si el micrófono no se pudo abrir. Pase el puntero por encima del botón para ver el motivo.

#### Ajustes del micrófono {#microphone-adjustments}

**Ajustes del micrófono**, al final, abre los controles que procesan el micrófono antes de que llegue a las aplicaciones. Mientras **Origen de entrada** esté en **Desactivado**, la línea aparece atenuada.

| Control | Qué hace |
|:--------|:---------|
| **Usar los ajustes del micrófono** | Activa o desactiva todos los ajustes. Con el interruptor desactivado, el micrófono pasa sin cambios y los controles deslizantes conservan sus valores |
| **Ganancia** | Sube o baja el volumen del micrófono (de -12 a +24 dB) |
| **Supresión de ruido** | Elimina el ruido de fondo constante, como un ventilador o un zumbido. Mueva el control a la derecha para una supresión más intensa, o a la izquierda para conservar más del sonido original. Del todo a la izquierda queda **Desactivada** |
| **Puerta de ruido** | Silencia el micrófono mientras se mantiene por debajo del nivel elegido. Del todo a la izquierda queda **Desactivada** |

- Un limitador evita que un micrófono amplificado sature.
- Los cambios se aplican al momento, sin reconectar.
- La supresión de ruido retrasa el micrófono unos 20 ms. Con todo desactivado, el micrófono pasa sin cambios.
- La prueba de **Micrófono** en **Diagnóstico** graba el micrófono tal como lo oyen las aplicaciones.

#### Cables para el micrófono {#microphone-cables}

Los dispositivos nuevos empiezan con un cable para el micrófono, si hay alguno instalado:

- El cable es VB-CABLE si está instalado y, si no, el Hi-Fi Cable, salvo que ese cable sea el **Origen de salida** del dispositivo.
- Un dispositivo clásico empieza en **Auto** y uno LE Audio en **Desactivado** (en LE Audio, **Auto** mantiene el micrófono abierto).
- Si el micrófono de un dispositivo está activado pero no tiene cable, BlueCaster le asigna uno en cuanto Windows muestra alguno.
- **Dispositivos de audio** y la configuración inicial sugieren los cables que faltan (consulte [Cables virtuales](#virtual-cables)).
- Un dispositivo añadido en **Dispositivos de audio** empieza de la misma forma.

Qué cable lleva qué:

| Cables instalados | El sonido viene de | El micrófono se reproduce en |
|:------------------|:-------------------|:-----------------------------|
| Ambos | El Hi-Fi Cable | VB-CABLE |
| Uno | Un dispositivo de salida de **Dispositivos de sonido**: el audio de un monitor o un televisor si lo hay (entre varios, la salida predeterminada de Windows) y, si no, la salida predeterminada de Windows | Ese cable |
| Ninguno, con el audio de un monitor o televisor y una tarjeta de sonido | El monitor o televisor | La tarjeta de sonido, en **Desactivado** |

- En el modo de desarrollador, puede poner el micrófono en **Activado** para que una aplicación que graba un dispositivo de salida (la captura de salida de audio de OBS) tome el micrófono de ahí. **Auto** no puede saber quién escucha una tarjeta de sonido.
- Si instala un cable más tarde, BlueCaster vuelve a configurar, como lo haría la configuración inicial, dos tipos de dispositivos: los que configuró automáticamente y los que están en **Predeterminado de Windows** con un micrófono así.
- Un origen de salida o un micrófono que haya elegido usted no se modifica.
- Un dispositivo en **Predeterminado de Windows** cuyo micrófono se reproduce en el cable que es la salida predeterminada de Windows también pasa a ese origen de sonido. Si no, el micrófono se oiría en los auriculares.

Qué ofrece la lista:

- La lista solo muestra los cables desde los que las aplicaciones pueden grabar.
- La lista deja fuera el cable que captura el propio BlueCaster: el **Origen de salida**, o la salida predeterminada de Windows con **Predeterminado de Windows**. No deja fuera el origen de salida de otro dispositivo convertido en predeterminado mientras ese dispositivo está conectado.
- La lista deja fuera también el otro lado de ese cable, porque el micrófono se mezclaría con la reproducción. Por ejemplo, *CABLE In 16ch* de VB-CABLE graba en el mismo *CABLE Output* que *CABLE Input*.
- Del mismo modo, mientras **Origen de entrada** no está en **Desactivado**, la lista **Origen de salida** deja fuera el cable en el que se reproduce el micrófono.
- *CABLE Input* y *CABLE Output* son los dos extremos de un mismo cable. Por eso, un origen de salida virtual y el micrófono a la vez necesitan dos cables. La pareja recomendada es el Hi-Fi Cable para el sonido y VB-CABLE para el micrófono (consulte [Cables virtuales](#virtual-cables)).
- Con **Desarrollador > Ajustes de la app > Mostrar todos los dispositivos de audio en las listas de fuentes** activado, ambas listas ofrecen todos los dispositivos:
  - Las salidas sin lado de grabación (altavoces, etc.) aparecen en **Monitorización**, ya que solo reproducen el micrófono.
  - El cable de 16 canales de VB-CABLE aparece como *CABLE Output · CABLE In 16ch*: primero el lado de grabación que comparte y después su propio nombre.
  - El cable del origen de salida aparece atenuado, con *(en uso como origen de salida)* tras su nombre.

Advertencias bajo **Origen de entrada**:

- Si el micrófono se reproduce en el Hi-Fi Cable y los lados de reproducción y de grabación del cable funcionan a frecuencias de muestreo distintas en la configuración de sonido de Windows, aparece una advertencia. Si las aplicaciones no oyen nada, ponga ambos a la misma frecuencia.
- El dispositivo del micrófono tampoco debe ser la salida predeterminada de Windows. Las aplicaciones oirían la reproducción mezclada con el micrófono, y un origen de salida en otro dispositivo no recibiría nada. Una advertencia lo indica.

#### Ecualizador {#equalizer}

**Ecualizador**, en cada dispositivo, ajusta el sonido que se le envía con hasta 16 puntos. Haga clic en la línea para abrirlo.

- El ecualizador está desactivado de forma predeterminada. Mientras está desactivado, el audio se envía tal como se captura, y el gráfico y sus controles aparecen atenuados.
- Un ecualizador nuevo empieza con diez puntos en las frecuencias estándar de 10 bandas (de 31 Hz a 16 kHz). Los diez están planos, así que el sonido no cambia hasta que mueva uno.
- Con el ecualizador activado, el gráfico muestra la curva de 20 Hz a 20 kHz:

| Acción | Cómo |
|:-------|:-----|
| Añadir un punto | Haga doble clic en el gráfico o haga clic en **Añadir punto** |
| Mover un punto | Arrástrelo: a izquierda o derecha cambia la frecuencia; arriba o abajo, la ganancia (±12 dB) |
| Cambiar su ancho (Q) | Gire la rueda del mouse sobre el punto |
| Cambiar su tipo o eliminarlo | Haga clic con el botón derecho en el punto: **Pico**, **Estante de graves**, **Estante de agudos**, **Corte de graves**, **Corte de agudos** |
| Escribir valores exactos | Haga clic en un punto, o elija su número en **Punto**, y use los campos bajo el gráfico (tipo, frecuencia, ganancia, Q) |
| Usar el teclado | Vaya a un punto con Tab. Las teclas de flecha lo mueven (Mayús: pasos más grandes), Re Pág / Av Pág cambian Q y Supr lo elimina |
| Volver a los diez puntos planos | **Restablecer** |
| Guardar los puntos en un archivo | **Exportar**: un archivo de texto en formato Equalizer APO, que también usan AutoEq y muchas otras aplicaciones de ecualización |

- Los cambios se aplican mientras el dispositivo transmite, sin reconectar.
- Un punto que arrastra suena mientras lo mueve y se guarda al soltarlo.
- Para que los realces no saturen, BlueCaster baja el nivel según el realce más alto de la curva, y un limitador mantiene los picos por debajo de la escala completa. Por eso, al subir una banda se oye más bajo el resto, en lugar de más alta esa banda.
- El ajuste se guarda por dispositivo, tanto en dispositivos clásicos como LE Audio.

#### Todos los dispositivos de audio {#all-audio-devices}

**Todos los dispositivos de audio**, encima de la lista, reúne los interruptores que se aplican a todos los dispositivos:

- **Sincronizar volumen de Windows** (consulte [Volumen](#volume))
- **Controlar la reproducción con los botones del dispositivo de audio** (consulte [Botones de los auriculares](#headphone-buttons))
- **Reconectar automáticamente** (consulte [Tiempos de espera de conexión](#connection-timeouts))

El **Tamaño máx. de paquete multimedia** de cada dispositivo está en la pantalla **Desarrollador** (consulte [Tamaño máximo del paquete multimedia](#max-packet)).

### Diagnóstico

Diagnóstico muestra cómo funciona el enlace y reúne lo que necesita un informe de errores.

#### Pestañas y herramientas {#diagnostics-tabs}

- **Calidad del enlace** durante la transmisión: tasa de bits real, paquetes, paquetes descartados antes del envío, audio perdido en la captura, cola de envío, el retardo que informa el dispositivo (consulte [Latencia](#latency)), tiempo de radio usado, señal (RSSI) y los canales AFH (consulte [Calidad del enlace y AFH](#link-quality)).
  - Mientras el micrófono de los auriculares está abierto, el enlace de llamada de un dispositivo clásico se mide de la misma forma: su códec (p. ej. mSBC) y lo que envía.
  - Una tarjeta **Micrófono** muestra entonces los paquetes que llegan de vuelta: recibidos, dañados en el aire y ocultados.
- **Radio**: los 79 canales Bluetooth de la banda de 2,4 GHz, con los que usa el enlace y los que evita el adaptador.
  - Debajo aparecen los canales Wi-Fi, con algunos consejos para mejorar el enlace.
  - En el modo de desarrollador, **Escanear** añade las redes Wi-Fi de 2,4 GHz cercanas (consulte [La pestaña Radio](#radio-tab)).
- **Detalles del códec** durante la transmisión: la carga útil multimedia, los encabezados, la trama del códec y las tramas por paquete. También muestra lo que anuncia el endpoint del dispositivo, junto a lo que está en uso:
  - SBC: el bitpool, las frecuencias de muestreo, los modos de canal, los bloques, las subbandas y la asignación de bits
  - AAC: los tipos de objeto, las frecuencias de muestreo, los canales, la tasa de bits máxima y VBR
  - los demás códecs: las frecuencias de muestreo, las profundidades de bits y la tasa de bits máxima
- **Micrófono**: prueba el micrófono de los auriculares de un dispositivo Bluetooth clásico mientras transmite. Los dispositivos LE Audio aún no son compatibles.
  1. **Grabar** abre el micrófono y graba hasta 10 segundos, con el nivel en la barra. Mientras tanto, el dispositivo suena con calidad de llamada. Si el micrófono aún no se ha abierto en esta conexión, el dispositivo se reconecta primero.
  2. **Reproducir** reproduce la grabación en los auriculares.

  Al salir de la pestaña termina la prueba, y la reproducción vuelve al códec del dispositivo.
- **Flujo de conexión**: las once etapas del último intento de conexión, cada una marcada como OK, Advertencia o Error, con el tiempo que tardó. **Copiar flujo** copia el flujo.
  - Las etapas son: inicio, adaptador Bluetooth, conexión ACL / AVDTP, detección de capacidades, selección de códec, captura de audio, configuración de la transmisión, codificador, inicio de la transmisión, envío de audio y mantenimiento de la conexión con desconexiones / reconexiones.
- **Registro**: el registro en directo.
  - Fíltrelo por nivel (todos, info y superiores, advertencias y errores, solo errores), por texto y por el intento de conexión actual (**Solo el intento actual**).
  - **Copiar registro visible** copia lo que se muestra.
  - **Abrir la carpeta de registros** abre la carpeta con los archivos de registro. A diferencia de **Copiar diagnóstico**, estos archivos no ocultan nada: incluyen direcciones Bluetooth y su nombre de usuario de Windows.
- **Iniciar captura HCI** / **Detener captura HCI** (consulte [Verificar el flujo multimedia](#verify-stream)).
- **Copiar diagnóstico**: copia un resumen al portapapeles, listo para pegar en un informe de errores. El resumen contiene la versión, el sistema operativo, el adaptador, el dispositivo de audio (códec, sus ajustes y su orden), el flujo, las advertencias / errores y el registro reciente.
  - **Ocultar direcciones Bluetooth** (activado de forma predeterminada) sustituye las direcciones por `<addr-1>`, `<addr-2>`... (la del adaptador, por `<adapter>`) y los nombres de dispositivo por `<device-1>`, `<device-2>`....
  - También se ocultan los números de serie USB, las rutas de archivo por encima de la carpeta de la aplicación (`<path>\BlueCaster\logs\...`) y su cuenta de Windows (nombre de usuario y SID).
  - Lo mismo se oculta en el informe de fallos y en los textos de error copiados para un informe de errores.

#### Informar de un problema {#report-a-problem}

1. En **Registro detallado**, elija **Detallado (debug)** o **Todo (trace, 1 hora)**. Ambos registran mucha más información sobre Bluetooth, USB, la captura de audio y la codificación.
2. Reproduzca el problema.
3. En **Paquete de diagnóstico**, haga clic en **Guardar…**. Elija si desea incluir las capturas HCI y si desea ocultar las direcciones Bluetooth en los archivos de texto. BlueCaster guarda un único `.zip`.
4. Haga clic en **Informar en GitHub** para abrir un nuevo informe de errores con la versión, la compilación de Windows, el adaptador, los auriculares, el códec, el modo de captura y la información de diagnóstico (con las direcciones ocultas) ya rellenados. El Explorador muestra el paquete para que pueda arrastrarlo.

- El nivel debug permanece activado 24 horas, también tras reiniciar (para problemas al iniciar), y después se desactiva automáticamente.
- Los paquetes se guardan en `logs\bundles\` de la carpeta de configuración. Se conservan los 3 más recientes.
- Un paquete contiene:
  - la información de diagnóstico
  - los archivos de registro del núcleo, de la ventana y del asistente de controladores
  - los informes de fallos
  - información del sistema: adaptadores Bluetooth USB y sus controladores, dispositivos emparejados en Windows, dispositivos de audio
  - la configuración y los ajustes de códec de cada dispositivo (nunca las claves de enlace)
  - el registrador de vuelo HCI
- Si es posible, BlueCaster mantiene el paquete por debajo del límite de 25 MB de los adjuntos de GitHub: primero los registros más recientes, hasta 48 MB de texto, las 5 grabaciones y los 2 minivolcados más recientes.

{: .note }
Deje las capturas HCI desactivadas salvo que se las hayan pedido. Las capturas HCI conservan las direcciones Bluetooth y los nombres de dispositivo, pero no las claves de emparejamiento.

#### Registro continuo {#always-recorded}

BlueCaster también registra algunos datos de forma continua, para que se pueda investigar incluso un problema que ocurrió una sola vez:

- **Registrador de vuelo HCI**: los últimos minutos de tráfico Bluetooth se guardan en memoria, con las cargas útiles multimedia recortadas y sin las claves de emparejamiento. Se escriben en `logs\hci\` cada vez que falla una transmisión o se pierde una conexión. Cada archivo ocupa unos pocos MB como máximo, y se conservan los 10 más recientes.
- **Informes de fallos**: si BlueCaster se bloquea, se guardan un minivolcado `.dmp` y un archivo `.txt` en `logs\crash\`. Se conservan los 5 más recientes de cada programa.

El uso del disco es limitado:

- El registro de un día normal ocupa bastante menos de 1 MB, y se conservan 7 días.
- Con el registro detallado, el archivo de un día contiene como máximo 100 MB de líneas debug y trace. Después, solo se registran info y superiores hasta el día siguiente.

### Desarrollador {#developer}

Esta pantalla aparece mientras **Configuración > Modo de desarrollador** está activado. Desarrollador sirve para probar dispositivos y resolver problemas, y la mayoría de los usuarios nunca la necesita. Algunos de sus ajustes solo funcionan con ciertos dispositivos. La pantalla tiene siete pestañas.

#### Ajustes de la app {#developer-app-settings}

| Ajuste | Qué hace | Predeterminado |
|:-------|:---------|:---------------|
| **Usar el mezclador de volumen** | Activa la pantalla **Mezclador de volumen**, la lista de aplicaciones del panel desplegable y el silencio de la salida (consulte [Mezclador de volumen y silencio de la salida](#volume-mixer)). No se recomienda: VB-CABLE es una forma mejor de mantener el PC en silencio | Desactivado |
| **Mostrar todos los dispositivos de audio en las listas de fuentes** | **Origen de salida** y **Origen de entrada**, en **Dispositivos de audio**, ofrecen todos los dispositivos, incluso los que no son adecuados (consulte [Cables para el micrófono](#microphone-cables)) | Desactivado |
| **Ocultar el aviso de dispositivos de audio virtuales** | Quita el aviso de que falta un cable de VB-Audio (consulte [Cables virtuales](#virtual-cables)) | Desactivado |
| **Incluir versiones alfa al buscar actualizaciones** | Ofrece también versiones alfa (consulte [Actualizaciones](#updates)) | Activado en las versiones alfa |

#### Ajustes de códec {#developer-codec-settings}

- Interruptores para averiguar por qué un dispositivo no suena: bit marcador RTP, registro de los primeros paquetes multimedia, configuración de AAC y opciones del codificador.
- El **Tamaño máx. de paquete multimedia** de cada dispositivo guardado (consulte [Tamaño máximo del paquete multimedia](#max-packet)).
- **Usar los ajustes de cada códec al elegir el códec automáticamente**: con la selección automática activada, el **…** de una tarjeta de códec se abre sin desactivarla. El códec que elige la selección automática se conecta entonces con esos ajustes en lugar de los predeterminados.
- **Igualar la frecuencia y la profundidad de bits a la salida del PC**: una frecuencia de muestreo o profundidad de bits en Automático sigue el formato del dispositivo de salida en la configuración de sonido de Windows, en lugar de usar 48 kHz.
  - De las frecuencias que el dispositivo anuncia para el códec, BlueCaster toma la del PC; si no está, la más cercana de la misma familia (múltiplos de 44,1 o 48 kHz), y si no, la más cercana por encima.
  - Una salida de 16 bits transmite a 16 bits.
- **Ignorar la tasa de bits máxima del dispositivo**: todos los códecs funcionan a la tasa de bits de la calidad elegida aunque el dispositivo anuncie un máximo inferior (la tasa de bits de LHDC V5, AAC u Opus 05, o el bitpool de SBC).
  - La pantalla **Códecs** ofrece entonces todas las calidades y bitpools.
  - Por encima de su máximo, un dispositivo puede cortarse o quedarse en silencio.
- **ABR más rápido y con tasas de bits más altas**: con ABR activado, LHDC V5 sube por encima de 400 kbps, hasta 1000 kbps o el máximo del dispositivo.
  - Por encima de 400 kbps, LHDC V5 baja de nivel en nivel cuando la conexión tiene problemas.
  - LDAC sube la calidad un nivel por segundo en lugar de cada 2 a 6 segundos.
  - Con una conexión débil, habrá más cortes.
- **Límite de la cola de envío**: cuánto tiempo puede esperar un paquete multimedia en la cola de envío antes de descartarse, de 50 a 2000 ms (vacío = 350 ms). El límite no reduce el retardo con un buen enlace (consulte [Latencia](#latency)).
- **Codificar al enviar**: mientras el enlace está atascado, el audio espera sin codificar en lugar de como paquetes ya codificados.
  - Con ABR activado (SBC, SBC XQ, LDAC, LHDC V5 y aptX Adaptive), ese audio se envía después a la tasa de bits a la que ABR haya bajado entretanto, no a la que estaba en uso cuando empezó el atasco.
  - El atasco en sí no se acorta: no se envía nada hasta que la radio se recupera. Solo la recuperación posterior necesita menos datos.
  - En ambos casos, el audio que espera más que el límite de la cola de envío se descarta. Diagnóstico cuenta el audio en espera como tiempo de espera en la cola de envío.

Todos estos ajustes están desactivados de forma predeterminada y se aplican al iniciarse la siguiente transmisión. Mientras alguno está activado, un aviso lo indica. **Desactivar todo** los restablece.

#### Fabricantes {#developer-vendors}

Fabricantes define si BlueCaster usa los protocolos propios de los auriculares: Huawei para LDAC, OPPO para Hi-Res y AirPods para la batería y el control de ruido (consulte [Códecs](#codecs)).

- Cada fabricante tiene **Protocolo del fabricante**:
  - **Automático** (el valor predeterminado): auriculares que indican ese fabricante, sea cual sea su nombre
  - **Siempre**: cualquier dispositivo
  - **Nunca**
- OPPO tiene además **Pedir Hi-Res en cada conexión (se reconecta cada vez)**.
- Los cambios se aplican al iniciarse la siguiente transmisión. Mientras haya algún ajuste cambiado, un aviso lo indica, y **Desactivar todo** los restablece.
- Estos ajustes no se usan mientras el modo de desarrollador está desactivado.

#### Registro {#developer-logging}

- Cuánto tiempo se conservan los archivos de registro (7 días de forma predeterminada).
- El límite de tamaño diario (100 MB de forma predeterminada).
- Un registro detallado permanente: sin el límite de 24 horas o 1 hora, y activo desde que se inicia el núcleo.
- La línea de estado de la transmisión, cada 10 segundos.
- **Añadir marcador**: escribe una línea numerada en el registro para que pueda encontrar ese momento más tarde.

Al desactivar el modo de desarrollador se restablecen los valores predeterminados.

#### Prueba con receptor par {#developer-receiver}

Transmite al receptor de medición de otro PC y compara lo que se envió con lo que llegó (consulte [Prueba con receptor par](#receiver)).

#### Chip {#developer-chip}

- Ejecuta un script de chip en un adaptador con WinUSB: solicitudes al chip, escritas o cargadas desde un archivo.
- La pestaña es para quien quiera añadir compatibilidad con un chip (consulte [Añadir compatibilidad con chips](chip-support#chip-scripts)).
- Las líneas que pueden cambiar el chip solo se ejecutan después de hacer clic en **Permitir ejecutarlas**.
- Para ello, Bluetooth se detiene y se vuelve a iniciar la próxima vez que se necesite.

#### Depuración {#developer-debug}

Experimentos, todos desactivados de forma predeterminada. En **Claves de emparejamiento y Windows**:

- **Copiar también las claves LE a Windows al restaurar el controlador original**: al hacer clic en **Restaurar el controlador original**, escribe en Windows las claves LE de BlueCaster (Long Term Key, EDIV, Rand, tamaño de clave, Identity Resolving Key).
  - Solo para los dispositivos de los que Windows ya guarda claves LE en ese adaptador.
  - Las claves antiguas de Windows se guardan en `pairing\replaced_windows_keys.json`, que solo puede leer su usuario de Windows.
- **Comparar con Windows** (requiere permiso de administrador): cuenta, para un adaptador, los dispositivos cuyas claves de enlace y claves LE coinciden en BlueCaster y Windows, son distintas o solo existen en uno de los dos.
  - El resultado solo muestra y registra números, nunca una dirección ni una clave, así que se puede compartir sin riesgo.
  - El resultado también enumera los nombres, tipos y tamaños de los valores que Windows guarda para el adaptador y sus dispositivos LE, nunca su contenido.

### Adaptador

Adaptador muestra sus adaptadores Bluetooth USB y configura su controlador y su firmware.

#### Lista de adaptadores {#adapter-list}

- Los adaptadores Bluetooth USB detectados, con su chip, dirección, ID USB, versión de Bluetooth, **Controlador** y **Firmware**.
- La lista se actualiza automáticamente al conectar o desconectar un adaptador.
- **Controlador** es **Controlador original** (el que instaló Windows o el fabricante; pase el puntero por encima para ver su nombre) o **Controlador WinUSB** (el que usa BlueCaster).
- Un adaptador Realtek muestra su dirección, tomada de su número de serie USB, incluso antes de usarse.
- En los demás adaptadores, la dirección y la versión de Bluetooth aparecen cuando el Bluetooth de Windows o BlueCaster ya ha usado el adaptador. Pase el puntero por encima de la línea para ver el motivo.
- Mientras se inicia un adaptador cuyo firmware carga el propio BlueCaster (Intel, MediaTek, Qualcomm), la pantalla muestra el progreso de la carga y si ha fallado.

#### Controlador y firmware {#adapter-driver-firmware}

- **Reemplazar por el controlador WinUSB** / **Restaurar el controlador original** (consulte [Instalación](setup#winusb)). Windows pide permiso de administrador cada vez, como con todos los botones que llevan un escudo.
- Al restaurar, BlueCaster pasa también a Windows sus emparejamientos más recientes de los dispositivos que Windows había emparejado a través de este adaptador. Así, esos dispositivos se conectan en Windows sin volver a emparejarlos.
- **Chip Bluetooth** sirve para el firmware, con **Descargar firmware**, **Abrir página de descarga** y **Abrir carpeta de firmware** (consulte [Firmware](setup#firmware)).
- Un adaptador de otro fabricante muestra en su lugar de dónde viene su firmware, como **Del controlador de MediaTek**, **De la carpeta de firmware** o **No necesario**. Muestra **Cargado** cuando BlueCaster ha cargado el firmware.
- Un adaptador Realtek cuyo firmware procede del controlador de Windows de Realtek muestra en su lugar **Usar firmware personalizado**. **Usar el firmware del controlador** deshace el cambio.

{: .note }
**Limitación:** al restaurar no se pasan las claves LE a Windows. Un dispositivo que Windows usa por LE (LE Audio) tendrá que volver a emparejarse en Windows. El modo de desarrollador permite probarlo: **Desarrollador > Depuración**.

#### Adaptadores que BlueCaster no puede usar {#unsupported-adapters}

- Un adaptador que BlueCaster no puede usar (algunos modelos de MediaTek y Qualcomm) conserva su controlador. Sus botones de WinUSB y de firmware aparecen desactivados.
- En el modo de desarrollador puede asignarle WinUSB de todos modos.
- **Leer datos del chip**, en un adaptador con WinUSB, guarda en `logs\probe\` las respuestas del chip a unos comandos de lectura, para quien quiera añadirle compatibilidad. Para ello, Bluetooth se detiene y se vuelve a iniciar la próxima vez que se necesite.
- Después, **Informar en GitHub** abre una incidencia con esos datos ya rellenados.

#### Bluetooth y Wi-Fi {#adapter-bluetooth-wifi}

- **Evitar canales Wi-Fi**: Automático, Desactivado o Manual (consulte [Calidad del enlace y AFH](#link-quality)). Al lado aparecen los canales Wi-Fi:
  - Automático: los que Automático evita en ese momento (solo lectura)
  - Desactivado: ninguno (solo lectura)
  - Manual: los que escriba usted
- **Pila Bluetooth**: detenida (se inicia con la primera búsqueda o conexión), iniciando, lista o error, y **Reiniciar Bluetooth**.

#### Dos adaptadores {#two-adapters}

- **Usar este adaptador** aparece en la tarjeta de cada adaptador cuando dos adaptadores tienen WinUSB. BlueCaster abre entonces ese adaptador en lugar del primero encontrado.
- Bluetooth se reinicia en el adaptador elegido, y la transmisión se vuelve a conectar.
- **Elegir automáticamente**, en la tarjeta del elegido, vuelve al primero encontrado.
- El adaptador en uso aparece como **En uso** y se nombra junto a **Pila Bluetooth**.
- Un adaptador elegido que aún no se usa aparece como **Elegido**. Bluetooth abre el adaptador en su próximo inicio, o bien otro programa está usando el adaptador.

### Configuración

| Sección | Ajustes |
|:--------|:--------|
| Apariencia | Idioma, tema (Sistema / Claro / Oscuro) |
| Inicio | **Iniciar con Windows** e **Iniciar en la bandeja** (consulte [Iniciar con Windows](#autostart)), **Minimizar en la bandeja del sistema** y **Abrir la ventana de la bandeja desde** (consulte [Bandeja y panel desplegable](#tray)) |
| Notificaciones | **Notificar cuando se conecta un dispositivo**: el dispositivo, su batería, el códec y sus ajustes; activado de forma predeterminada |
| | **Avisar cuando la batería esté baja**: **Por debajo del 20%** (el valor predeterminado), **Por debajo del 10%**, **Por debajo del 5%** o **Nunca**. Una vez por conexión, y de nuevo solo después de que la batería haya subido 5 puntos por encima del umbral |
| Actualizaciones | **Buscar actualizaciones**, **Buscar actualizaciones al iniciar**, **Incluir versiones preliminares al buscar actualizaciones** (también ofrece versiones beta), **Actualizar ahora** (consulte [Actualizaciones](#updates)) |
| Avanzado | **Modo de desarrollador** (véase más abajo), **Carpeta de configuración** con **Abrir la carpeta de configuración**, **Ejecutar la configuración inicial** |

**Modo de desarrollador** se aplica sin reiniciar. Añade:

- la pantalla [Desarrollador](#developer)
- la **Estructura de las tramas** de SBC en los ajustes del códec
- las claves de emparejamiento en la etiqueta **Servicios** de **Dispositivos de audio** (consulte [Servicios y claves de emparejamiento](#shared-pairing))
- el códec **Opus (PipeWire)**
- **Leer datos del chip** en **Adaptador**
- más detalles en el registro

**Salir de BlueCaster** está al final de la página.

La pantalla **Acerca de** muestra:

- la versión y la licencia de BlueCaster
- en **Software de terceros**: las bibliotecas, **Licencias de terceros**, una nota de que los cables de VB-Audio son donationware de VB-Audio y el diálogo de los cables (**Dispositivos de audio virtuales**)

### Configuración inicial

El **Asistente de configuración** se abre en el primer inicio, cuando aún no hay ningún dispositivo de audio o ningún adaptador con WinUSB. El asistente se sigue abriendo hasta que lo termine u omita una vez. **Configuración > Ejecutar la configuración inicial** lo vuelve a abrir. Consulte [Instalación](setup#first-run).

1. Elija el adaptador, el controlador y el firmware. Los dispositivos que Windows emparejó a través del adaptador aparecen primero, porque dejarán de funcionar con Windows.
2. Busque sus dispositivos de audio.
   - Conectar guarda el dispositivo con los mejores ajustes para él y lo conecta.
   - Para un dispositivo que emparejó Windows, BlueCaster pregunta antes.
   - **Importar emparejamientos de Windows** muestra los dispositivos que Windows emparejó a través de este adaptador (consulte [Servicios y claves de emparejamiento](#shared-pairing)).
   - **Siguiente** funciona sin dispositivo. Puede añadir uno más tarde en **Dispositivos de audio**.
3. Elija la **Configuración general**: tema, **Iniciar con Windows** e **Iniciar en la bandeja** (la primera configuración activa ambos), notificaciones y **Buscar actualizaciones al iniciar**.

## Bandeja y panel desplegable {#tray}

BlueCaster sigue ejecutándose en la bandeja del sistema, con o sin la ventana.

- **Haga clic con el botón izquierdo** en el icono de la bandeja para abrir el panel desplegable.
  - El panel muestra el dispositivo y su estado, **Conectar** / **Desconectar**, el volumen, el selector de dispositivos, el códec (una lista para elegirlo, como en Inicio), la calidad del enlace y **Abrir BlueCaster**.
  - La altura del panel se ajusta a su contenido. Pulse Esc o haga clic fuera para ocultarlo.
  - Si un error necesita una pantalla de la ventana principal (Códecs, Dispositivos de audio, el adaptador), su botón abre la ventana en esa pantalla.
- **Haga clic con el botón derecho** para abrir el menú. El menú se abre al instante, sin iniciar la ventana. Contiene:
  - **Abrir BlueCaster**
  - los 10 primeros dispositivos por nombre: las entradas LE Audio llevan «(LE Audio)» y el dispositivo que transmite aparece marcado. Haga clic en uno para conectarlo.
  - los modos de **Control de ruido** mientras transmite a unos AirPods, con el modo actual marcado
  - **Desconectar** y **Salir**
- La información sobre herramientas indica si BlueCaster está inactivo o conectado.

### Dónde se abre el panel desplegable {#flyout-position}

**Configuración > Abrir la ventana de la bandeja desde** define dónde se abre el panel desplegable. El valor predeterminado es **Icono de la bandeja**.

| Opción | El icono de la bandeja abre | El panel desplegable |
|:-------|:----------------------------|:---------------------|
| **Icono de la bandeja** | El panel desplegable | Se abre desde el icono de la bandeja |
| **Configuración rápida (botón de volumen)** (Windows 11) | La ventana principal | Se abre junto con la Configuración rápida, encima de sus paneles, y se cierra con ellos. Puede usar el panel ahí sin cerrarlos. Si la pantalla no es lo bastante alta, el panel se abre a su izquierda |
| **Ningún sitio** | La ventana principal | No se abre |

### Minimizar y cerrar {#tray-minimize}

- Con **Configuración > Minimizar en la bandeja del sistema** activado (el valor predeterminado), al minimizar o cerrar la ventana solo se oculta en la bandeja. La transmisión continúa.
- Con el ajuste desactivado, la ventana se minimiza en la barra de tareas, y al cerrarla se cierra BlueCaster.
- **Salir** en el menú de la bandeja, o **Configuración > Salir de BlueCaster**, detiene la transmisión, libera el adaptador y cierra BlueCaster por completo.

## Iniciar con Windows {#autostart}

**Configuración > Iniciar con Windows** inicia BlueCaster al iniciar sesión.

- Con **Iniciar en la bandeja** activado, BlueCaster se inicia en segundo plano: solo aparece el icono de la bandeja, desde el que puede abrir la ventana.
- Con **Iniciar en la bandeja** desactivado (el valor predeterminado), se abre la ventana principal.
- Al instalar la v2 sobre la v1 se activa **Iniciar en la bandeja**, porque la v1 siempre se iniciaba en la bandeja.

<details markdown="1">
<summary>Dónde se guarda el ajuste</summary>

- El ajuste es el valor `BlueCaster` en `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`.
- Sus datos son `"<folder>\bluecaster-core.exe"`, seguidos de `--background` si **Iniciar en la bandeja** está activado.
- Para desactivar el ajuste manualmente, elimine ese valor.

</details>

## Carpeta de configuración {#settings-folder}

BlueCaster guarda su configuración, los dispositivos guardados, los emparejamientos y los registros en `%AppData%\BlueCaster` (**Configuración > Abrir la carpeta de configuración**). Para usar otra carpeta, por ejemplo una que comparten varias instalaciones de Windows en el mismo equipo, establezca la variable de entorno `BLUECASTER_CONFIG_DIR` en esa carpeta:

1. Salga de BlueCaster (**Configuración > Salir de BlueCaster**).
2. Para conservar su configuración actual, copie todo el contenido de `%AppData%\BlueCaster` en la nueva carpeta.
3. Abra **Editar las variables de entorno de esta cuenta** desde el menú Inicio. Agregue una variable llamada `BLUECASTER_CONFIG_DIR` y escriba la carpeta como valor, por ejemplo `D:\BlueCaster`.
4. Cierre la sesión, vuelva a iniciarla e inicie BlueCaster.

- Las letras de unidad pueden variar entre instalaciones. En cada instalación, escriba la ruta tal como la ve esa instalación.
- Las instalaciones que usan el mismo adaptador Bluetooth también comparten los emparejamientos: unos auriculares emparejados en una instalación se conectan en las demás sin volver a emparejarlos.

{: .warning }
No ejecute BlueCaster en dos instalaciones con la misma carpeta a la vez.

## Modo CLI

`bluecaster-core.exe --cli` transmite desde una consola con el mismo núcleo que la ventana.

- Cierre antes BlueCaster (bandeja > **Salir**), porque solo un programa a la vez puede usar el adaptador.
- La CLI no lee los ajustes de los dispositivos guardados. Todo se indica mediante opciones.

### Básico

```bash
# Seleccionar automáticamente el mejor códec
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF
```

- Ctrl+C detiene la transmisión.
- La CLI muestra el estado, el códec y la tasa de bits y, al final, el número de paquetes enviados y descartados.

### Selección de códec

```bash
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c ldac      # LDAC
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c aptxhd    # aptX HD
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c aptxll    # aptX Low Latency
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c aptx      # aptX
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c aac       # AAC
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c sbc       # SBC
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c lhdcv5    # LHDC V5
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c opus      # Opus (48 kHz, 256 kbps)
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c opus05    # Opus 05 de PipeWire (hacia receptores PipeWire)
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c aptxad    # aptX Adaptive (48 kHz; --rate 96000 para 96 kHz)
```

**Prioridad de la selección automática:** LHDC V5 > LDAC > aptX Adaptive > Opus > aptX HD > aptX > aptX LL > AAC > SBC XQ > SBC. FastStream y Opus 05 solo se usan si se eligen.

Si los auriculares no ofrecen el códec solicitado, la CLI se detiene con un error que explica el motivo. Para evitarlo:

- Use `-c auto` (el valor predeterminado) para usar el mejor códec que ofrezcan los auriculares.
- O añada `--fallback` para pasar al mejor códec que ofrezcan en lugar del solicitado, como hace la aplicación (consulte [Familia aptX y aptX Adaptive](#aptx-compatibility)).

### Calidad

```bash
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c ldac -q hq   # Alta, 990 kbps (predeterminado)
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c ldac -q sq   # Media, 660 kbps
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c ldac -q mq   # Baja, 330 kbps

# LHDC V5: hq 1000 / mhq 900 / sq 500 / mq 400 kbps
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c lhdcv5 -q sq   # Media, 500 kbps

# aptX Adaptive: hq 427 / ll 265 kbps
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c aptxad -q ll   # Baja latencia
```

- Los demás códecs no tienen ajuste de calidad. Funcionan como `hq`, con la tasa de bits más alta que aceptan los auriculares.
- En aptX, aptX HD, aptX LL y FastStream, la tasa de bits la fija el códec.
- Un nivel que el códec no tiene funciona como `hq`: `mhq` en cualquier códec salvo LHDC V5, `sq` / `mq` en aptX Adaptive y `ll` en cualquier códec salvo aptX Adaptive.

### ABR (tasa de bits adaptativa) {#abr}

ABR reduce automáticamente la tasa de bits cuando la conexión Bluetooth es inestable y la vuelve a subir cuando las condiciones mejoran. En la ventana, ABR está en los ajustes de cada códec (**...** en su tarjeta de **Códecs**).

```bash
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c ldac -a
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c lhdcv5 -a
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c aptxad -a
```

| Códec | Qué hace ABR |
|:------|:-------------|
| LDAC | Cambia entre sus modos de calidad |
| LHDC V5 | Se mantiene entre 160 y 400 kbps. Pasa al nivel más bajo en cuanto la conexión tiene problemas y luego sube un nivel cada 5 s |
| aptX Adaptive | Cambia entre sus niveles dentro de Alta (consulte [aptX Adaptive](#aptx-adaptive)) |
| SBC, SBC XQ | Baja el bitpool en 2 y lo sube en 1 cada segundo |

Con SBC, SBC XQ, LHDC V5 y aptX Adaptive, un dispositivo que funciona bien un paso más abajo se queda en ese paso:

- Si la conexión ha tenido que bajar desde un bitpool o nivel, ese paso solo se vuelve a probar al cabo de 10 s.
- La espera se duplica cada vez que la conexión tiene que volver a bajar desde ahí, hasta 2 minutos.
- Tras un minuto sin problemas en ese paso, la espera vuelve a empezar desde el principio.

### Detección de dispositivos

Ponga antes los auriculares en modo de emparejamiento.

```bash
# Dispositivos cercanos, encontrados con el adaptador USB (10 segundos; --scan 20 para más tiempo)
bluecaster-core.exe --cli --scan
```

### Todas las opciones {#all-options}

| Opción | Descripción |
|:-------|:------------|
| `-d <addr>` | Dirección Bluetooth de los auriculares / del receptor (`AA:BB:CC:DD:EE:FF`; predeterminado: el primer dispositivo de audio emparejado con Windows) |
| `--device-name <name>` | El nombre del dispositivo, con `-d`, como en un dispositivo guardado |
| `--noise-control <mode>` | AirPods: cambia a este modo de control de ruido (`off`, `anc`, `transparency`, `adaptive`) en cuanto los auriculares lo admitan |
| `-l` | Mostrar los dispositivos Bluetooth emparejados con Windows y salir |
| `-u <adapter>` | El adaptador USB que se usa cuando varios tienen WinUSB: ID de instancia, ruta de dispositivo o `VID:PID` (p. ej. `0bda:8771`) |
| `-c <codec>` | `ldac`, `aptxhd`, `aptxll`, `aptx`, `aptxad`, `aac`, `sbcxq`, `sbc`, `lhdcv5`, `opus`, `opus05`, `faststream`, `auto` (predeterminado: `auto`) |
| `-q <mode>` | Calidad: `hq` (Alta, predeterminado); LDAC y LHDC V5 también `sq` (Media) y `mq` (Baja); LHDC V5 también `mhq` (Media-alta); aptX Adaptive también `ll` (Baja latencia). Los demás códecs funcionan como `hq` con cualquier nivel |
| `-a` | ABR (LDAC, LHDC V5 y aptX Adaptive; SBC / SBC XQ: bitpool adaptativo) |
| `--fallback` | Si los auriculares no ofrecen el códec de `-c`, pasar al mejor que ofrezcan, como hace la aplicación, en lugar de detenerse con un error |
| `-m <mode>` | Modo de captura: `loopback` (predeterminado), `virtual`, `app` |
| `--audio-device <id>` | Dispositivo de reproducción para `-m virtual` |
| `--app <exe>` | Ejecutable para `-m app` (p. ej. `spotify.exe`) |
| `--headset-mic` | Micrófono de los auriculares (consulte [Dispositivos de audio](#audio-devices)): reproduce el micrófono de los auriculares en `--mic-output`; mientras tanto, un dispositivo clásico suena con calidad de llamada. Con `--le-audio`, usa la configuración de LE Audio que también transporta el micrófono |
| `--mic-output <name>` | El dispositivo de salida en el que se reproduce el micrófono, indicado por parte de su nombre (p. ej. `"CABLE Input"`; predeterminado: la salida predeterminada de Windows), o un archivo `.wav` en el que escribir |
| `--voice-codec <cvsd\|msbc\|lc3_swb>` | Con `--headset-mic` y un dispositivo clásico: el mejor códec de llamada que se usará (el siguiente inferior si los auriculares no lo admiten; predeterminado: el mejor que admiten ambos lados) |
| `--mic-rate <Hz>` | Con `--headset-mic --le-audio`: la frecuencia de muestreo del micrófono (p. ej. `16000`; si los auriculares no la admiten, se usa la primera que admitan) |
| `--mic-gain <dB>` | Con `--headset-mic`: la ganancia del micrófono (de -12 a 24; predeterminado 0) |
| `--mic-noise-suppression` | Con `--headset-mic`: suprime el ruido del micrófono |
| `--rate <hz>` | Frecuencia de muestreo de captura (predeterminado: 48 kHz, u otra frecuencia que anuncie el dispositivo si no tiene 48 kHz) |
| `--bits <16\|24>` | Profundidad de bits (predeterminado: 24 si el códec la transporta) |
| `--max-packet <bytes>` | Tamaño máximo del paquete multimedia, 679-1679, predeterminado 1023 (consulte [Tamaño máximo del paquete multimedia](#max-packet)) |
| `--sbc-blocks <n>`, `--sbc-subbands <n>`, `--sbc-alloc <method>`, `--sbc-bitpool <n>` | Estructura de las tramas de SBC / SBC XQ: bloques 4/8/12/16 (predeterminado 16), subbandas 4/8 (predeterminado 8), asignación `loudness` (predeterminado) o `snr`, bitpool (predeterminado: según la calidad) |
| `--sbc-mode <mode>` | Modo de canal de SBC: `joint_stereo` (predeterminado), `stereo`, `mono` (el canal dual es `-c sbcxq`) |
| `--afh <auto\|off\|6,11>` | Clasificación de canales AFH del host (consulte [Calidad del enlace y AFH](#link-quality)) |
| `--remote-sink <host[:port]\|auto>` | Mostrar lo que recibe el receptor par; sin `-d`, transmitir a ese receptor (consulte [Prueba con receptor par](#receiver)) |
| `--scan [seconds]` | Mostrar los dispositivos cercanos y salir (predeterminado: 10 segundos) |
| `--probe` | Guardar en `logs\probe\` las respuestas del adaptador a comandos de lectura y salir, para adaptadores que BlueCaster aún no puede usar (consulte [Añadir compatibilidad con chips](chip-support)) |
| `--script <file>`, `--allow-writes` | Ejecutar un script de chip en el adaptador, guardar su informe y salir; `--allow-writes` permite ejecutar las líneas que pueden cambiar el chip (consulte [Añadir compatibilidad con chips](chip-support#chip-scripts)) |
| `-h` | Mostrar la ayuda. También muestra las opciones de LE Audio (consulte [LE Audio](#le-audio)) |
| `--services` | Mostrar los servicios que el dispositivo anuncia por SDP una vez iniciada la transmisión |

#### Opciones para desarrollo y pruebas {#cli-dev-options}

Consulte [Compilación](building#emu).

| Opción | Descripción |
|:-------|:------------|
| `--hci-tcp <host:port>` | Un controlador virtual por TCP en lugar del adaptador WinUSB |
| `--test-tone` | 1 kHz a la izquierda / 1,5 kHz a la derecha en lugar del audio capturado |
| `--duration <s>` | Detenerse tras ese número de segundos |
| `--sessions <n>` | Transmitir n veces seguidas, como Desconectar / Conectar en la aplicación |
| `--restart` | Con `--sessions`: reiniciar Bluetooth entre sesiones |
| `--restart-on-link` | Reiniciar la sesión en cuanto su enlace está activo, como ocurre al cambiar un ajuste durante la conexión |
| `--wait-off` | Apagar los auriculares no termina la ejecución |
| `--eq <Hz>:<dB>[:<Q>[:<type>]],...` | El ecualizador activado con estos puntos; tipo `peak`, `lowshelf`, `highshelf`, `highpass` o `lowpass` |
| `--hci-capture <file.pklg>` | Captura HCI de toda la ejecución |

#### Ejecutar sin --cli {#without-cli}

- Sin `--cli`, `bluecaster-core.exe` se ejecuta como programa residente y también inicia la ventana.
- `--background` inicia solo el icono de la bandeja. **Iniciar con Windows** lo usa cuando **Iniciar en la bandeja** está activado.
- `bluecaster-core.exe --quit` pide a un BlueCaster en ejecución que detenga la transmisión y se cierre. Lo usa el instalador.

## Modos de captura {#capture-modes}

El modo de captura decide qué audio llega a los auriculares. BlueCaster admite cuatro modos, que se eligen como **Origen de salida** en **Dispositivos de audio**: **Predeterminado de Windows** (el primero, aparte) o una entrada de **Dispositivos de sonido**, **Dispositivo virtual** o **Aplicación**. Cada modo captura el audio en un punto distinto de su recorrido:

| Modo | Qué graba |
|:-----|:----------|
| Predeterminado de Windows | Lo que reproduce el dispositivo de salida predeterminado de Windows: todas las aplicaciones mezcladas |
| Dispositivo virtual | Lo que las aplicaciones reproducen en el dispositivo seleccionado (p. ej., VB-CABLE) |
| Un dispositivo de sonido | Lo que reproduce un dispositivo de salida (altavoces, unos auriculares USB, un televisor, ...) |
| Aplicación | Solo lo que reproduce una aplicación (y sus procesos secundarios), después del procesamiento propio de la aplicación. Requiere Windows 11 o Windows 10 versión 2004 (compilación 19041) o posterior |

```mermaid
---
config:
  flowchart:
    wrappingWidth: 480
    rankSpacing: 30
---
flowchart TD
    apps["Aplicaciones"] --> out["Dispositivo de salida<br>(altavoces, televisor HDMI, ...)"]
    apps --> virt["Dispositivo virtual<br>(VB-CABLE, ...)"]
    out --> there["También suena allí"]
    out -.->|"Predeterminado<br>de Windows /<br>un dispositivo de sonido"| bc["BlueCaster"]
    virt -.->|"Dispositivo virtual"| bc
    apps -.->|"Aplicación:<br>una sola aplicación"| bc
    bc --> hp["Auriculares Bluetooth"]
```

- **Dispositivos de audio** muestra la misma explicación en **Origen de salida**.
- Un dispositivo nuevo captura **Predeterminado de Windows**, que funciona sin instalar nada más. Si hay un cable virtual instalado, consulte [Cables para el micrófono](#microphone-cables) para ver con qué empieza un dispositivo nuevo. Puede elegir otro origen en **Dispositivos de audio**.
- En Dispositivo virtual, la lista **Origen de salida** solo muestra los dispositivos que BlueCaster detecta como dispositivos de audio virtuales.

{: .note }
Capturar **Predeterminado de Windows** copia el audio. No quita el audio del dispositivo de salida predeterminado, así que el audio también suena allí (altavoces, auriculares con cable, un televisor HDMI, ...). Para oírlo solo en los auriculares Bluetooth, use un dispositivo virtual como VB-CABLE.

### Salida predeterminada de Windows mientras hay conexión {#default-output-while-connected}

Con un dispositivo virtual o un dispositivo de sonido, **Usar como salida predeterminada de Windows mientras hay conexión** convierte el dispositivo seleccionado en la salida predeterminada de Windows durante la transmisión. Así, las aplicaciones reproducen en él sin cambiar la configuración de Windows.

- Al detenerse la transmisión, BlueCaster vuelve al dispositivo predeterminado anterior.
- El interruptor está disponible en el modo de desarrollador. Con el modo de desarrollador desactivado, siempre está activado, diga lo que diga el ajuste.
- El dispositivo de comunicación predeterminado (el que usan las aplicaciones de llamadas) no se cambia.
- Algunas aplicaciones siguen reproduciendo en el dispositivo anterior hasta que se reinician.
- Si BlueCaster se cierra de forma inesperada, el dispositivo predeterminado no se restaura. Cámbielo en la configuración de Sonido de Windows.
- Windows no tiene una API pública para cambiar el dispositivo predeterminado. BlueCaster usa la interfaz no documentada IPolicyConfig, igual que otras herramientas para cambiar de dispositivo de audio (Windows 10 y 11).

### Cables virtuales {#virtual-cables}

Se recomienda el **Hi-Fi Cable** de VB-Audio para el sonido, porque es el que menos retardo añade. Aparece como *HiFi-Cable & ASIO-Bridge* en [la página de VB-Audio](https://vb-audio.com/Cable/). Para el micrófono de los auriculares se recomienda **VB-CABLE**.

- Mientras falte alguno de los dos cables, **Dispositivos de audio** y la configuración inicial muestran un aviso que no se puede cerrar. Cuando ambos están instalados, una línea verde lo confirma.
- **Desarrollador > Ajustes de la app > Ocultar el aviso de dispositivos de audio virtuales** oculta ambos.
- El enlace **Más información** del aviso muestra los dos cables. El mismo diálogo también se abre desde **Acerca de**.

Instalar y desinstalar:

- **Instalar**, en VB-CABLE, descarga de VB-Audio su paquete de VB-CABLE (1,3 MB) y lo instala sin modificarlo, con una solicitud de permiso de administrador.
  - Si la descarga falla, **Descargar** abre en su lugar la página de VB-Audio.
  - Si el cable no aparece, reinicie Windows.
- **Descargar**, en el Hi-Fi Cable, abre la página de VB-Audio. El Hi-Fi Cable incluye ASIO Bridge, el programa con el que se instala.
- Un cable instalado tiene **Desinstalar**. Este botón ejecuta el propio instalador de VB-Audio para quitar el cable y después busca cambios de hardware, como el Administrador de dispositivos (una sola solicitud de permiso de administrador). Si el cable sigue apareciendo después, reinicie Windows.
- Un dispositivo que usaba un cable eliminado se vuelve a configurar con los que quedan, como si fuera nuevo.

{: .note }
Ambos cables son donationware de VB-Audio ([vb-cable.com](https://vb-cable.com/)), como indica **Acerca de**, y las donaciones van a VB-Audio. En una empresa u otra organización, VB-Audio pide una licencia por instalación ([licencias](https://vb-audio.com/Services/licensing.htm)).

### Dispositivos de sonido {#sound-devices}

Una salida que no usa, como el audio HDMI de un monitor, puede sustituir a un cable virtual.

- En **Dispositivos de sonido**, la lista **Origen de salida** muestra cada dispositivo de salida de Windows una sola vez. El cable de 16 canales de VB-CABLE solo aparece con **Desarrollador > Ajustes de la app > Mostrar todos los dispositivos de audio en las listas de fuentes**.
- BlueCaster graba lo que reproduce el dispositivo elegido. Como con un dispositivo virtual, BlueCaster convierte el dispositivo elegido en la salida predeterminada de Windows durante la transmisión (consulte [Salida predeterminada de Windows mientras hay conexión](#default-output-while-connected)).
- **Sincronizar volumen de Windows** sincroniza el volumen de ese dispositivo.
- Si el dispositivo no está disponible al conectar (desenchufado o deshabilitado), BlueCaster envía **Predeterminado de Windows** en su lugar, y el estado de la conexión lo indica. **Dispositivos de audio** muestra el dispositivo como no conectado.

{: .warning }
Los dispositivos de sonido y los dispositivos virtuales usan el modo compartido de WASAPI. Con la frecuencia de muestreo en Automático (también con la selección automática), BlueCaster pide 48 kHz o, si los auriculares no tienen 48 kHz, otra frecuencia que anuncien (primero 44,1 kHz). WASAPI remuestrea a esa frecuencia el **Formato predeterminado** del dispositivo. Para usar LDAC a 96 kHz, elija 96 kHz en los ajustes del códec. No hace falta cambiar el **Formato predeterminado** en **Configuración de sonido > Propiedades del dispositivo > Opciones avanzadas**.

### Modo exclusivo {#exclusive-mode}

Una aplicación que reproduce en modo exclusivo (a menudo llamado «WASAPI Exclusive») envía su audio directamente al dispositivo, sin pasar por el mezclador de Windows. Entonces BlueCaster no puede grabar ese audio desde el dispositivo.

- Con un cable virtual, BlueCaster graba en su lugar el lado de grabación del cable (*CABLE Output*), que sigue recibiendo el audio de la aplicación. Cuando la aplicación libera el cable, BlueCaster vuelve automáticamente a grabar del cable.
- La mayoría de los dispositivos de sonido no tienen ese lado de grabación. Mientras la aplicación ocupa el dispositivo, los auriculares no reciben audio, e Inicio avisa bajo los auriculares de que otra aplicación tiene el control exclusivo del dispositivo.

Para evitarlo:

1. Abra **Panel de control > Sonido**.
2. En la pestaña **Reproducción**, seleccione el dispositivo y haga clic en **Propiedades**.
3. En la pestaña **Opciones avanzadas**, desactive **Permitir que las aplicaciones tomen el control exclusivo de este dispositivo**.

También puede cambiar la aplicación al modo compartido en su configuración de audio.

### Mezclador de volumen y silencio de la salida {#volume-mixer}

En el modo de desarrollador, con **Desarrollador > Ajustes de la app > Usar el mezclador de volumen** activado, BlueCaster puede silenciar la salida del PC y ajustar el volumen de cada aplicación.

- **Silenciar la salida predeterminada de Windows mientras hay conexión** (en la pantalla **Mezclador de volumen**; desactivado de forma predeterminada) silencia ese dispositivo durante la transmisión y le quita el silencio al terminar.
  - El silencio se aplica con todos los orígenes de captura salvo el tono de prueba.
  - El silencio no afecta a lo que captura BlueCaster.
- La tecla de silencio de Windows silencia entonces los auriculares: BlueCaster envía silencio. Vuelva a pulsar la tecla para reanudar. El dispositivo sigue silenciado.
- Las teclas de volumen, que en Windows también quitan el silencio, mantienen el dispositivo silenciado y los auriculares sonando.
- Con un dispositivo LE Audio, la tecla de silencio solo mantiene silenciado el dispositivo.
- Un dispositivo que silenció usted sigue silenciado.
- Con el modo de desarrollador desactivado, nunca se silencia, diga lo que diga este ajuste.
- La pantalla **Mezclador de volumen** y el panel desplegable ajustan el volumen de cada aplicación, con o sin el silencio. Siguen funcionando con la salida silenciada, cuando el mezclador de Windows puede cortar el sonido.
- Si la salida predeterminada de Windows es un dispositivo virtual, silenciarla también puede dejar sin sonido la transmisión. En ese caso, desactive el silencio.

{: .warning }
Si BlueCaster se cierra de forma inesperada, el dispositivo queda silenciado. Quite el silencio en Windows.

### Modo Aplicación {#application-mode}

El modo Aplicación envía el audio de una sola aplicación, por ejemplo un reproductor de música, un navegador o una aplicación de efectos.

1. En **Dispositivos de audio**, abra la lista **Origen de salida**. En Aplicación, la lista muestra las aplicaciones que están reproduciendo audio en ese momento.
2. Si su aplicación no aparece, inicie la reproducción en ella y haga clic en **Actualizar** junto a la lista.
3. Elija la aplicación.

- Se incluyen los procesos secundarios de la aplicación, así que también funciona un navegador que reproduce el audio desde un proceso aparte.
- No es necesario que la aplicación esté en ejecución. BlueCaster se conecta igualmente a los auriculares y empieza a enviar audio en cuanto se inicia la aplicación.
- Si la aplicación se cierra durante la transmisión, BlueCaster sigue conectado y vuelve a capturar la aplicación cuando se reinicia.
- La aplicación también sigue sonando en su propio dispositivo de salida. Para oírla solo en los auriculares, silencie ese dispositivo de salida (su volumen general). Esto no afecta a lo que captura BlueCaster.
- El control deslizante de la aplicación en el Mezclador de volumen de Windows cambia el nivel que se envía a los auriculares (y el de su dispositivo de salida).
- El volumen general y las teclas de volumen no cambian el audio enviado. Con **Sincronizar volumen de Windows** activado, cambian en su lugar el volumen de los auriculares (consulte [Volumen](#volume)).
- Windows convierte el audio a la frecuencia de muestreo que pide BlueCaster, así que el formato del dispositivo en la configuración de Sonido no lo limita.
- Windows 10 anterior a la versión 2004 (compilación 19041) no permite capturar por aplicación. En esas versiones, al conectar un dispositivo configurado con captura de Aplicación aparece un error que le pide elegir otro origen de salida.

{: .warning }
No silencie la aplicación en el Mezclador de volumen de Windows, porque los auriculares también recibirían silencio.

### Volumen {#volume}

Durante la transmisión, el control deslizante **Volumen** de Inicio y del panel desplegable de la bandeja ajusta el volumen en los propios auriculares. Así, el audio enviado conserva toda su resolución.

- El control deslizante funciona si los auriculares admiten el volumen absoluto de AVRCP. Si no, aparece desactivado.
- El altavoz junto al control deslizante silencia (volumen 0 en los auriculares) y quita el silencio (restaura el volumen anterior).
- Con el volumen a 0, BlueCaster envía silencio, porque muchos auriculares siguen sonando débilmente a su volumen más bajo. Esto se aplica sea cual sea la forma en que se ajustó el volumen 0: el altavoz, el control deslizante, Windows o los botones de los auriculares.
- El control deslizante también sigue los botones de volumen y los controles táctiles de los auriculares.
- BlueCaster guarda el volumen de cada dispositivo de audio y lo restaura en cuanto el dispositivo se conecta, antes de enviar audio. Así, el volumen de un dispositivo no se traslada a otro.

#### Sincronizar volumen de Windows {#windows-volume-sync}

**Sincronizar volumen de Windows** (en **Dispositivos de audio**, para todos los dispositivos; activado de forma predeterminada) vincula un volumen de Windows con el volumen de los auriculares durante la transmisión, de modo que ambos cambian a la vez. Con la sincronización desactivada, el volumen de Windows y el de los auriculares son independientes.

El volumen de Windows sincronizado es el del dispositivo que captura BlueCaster:

| Origen de salida | Volumen sincronizado |
|:-----------------|:---------------------|
| **Predeterminado de Windows**, una aplicación | El dispositivo de salida predeterminado |
| Un dispositivo virtual, un dispositivo de sonido | El dispositivo seleccionado |

- Los botones y gestos de volumen de los auriculares y el control deslizante **Volumen** cambian el volumen de Windows sincronizado. El control deslizante de ese volumen en la configuración de sonido cambia el volumen de los auriculares.
- Las teclas de volumen y el control de volumen de Windows siempre actúan sobre el dispositivo de salida predeterminado. Solo cambian el volumen de los auriculares cuando el dispositivo de salida predeterminado es el sincronizado. Siempre es así, salvo con un dispositivo virtual o un dispositivo de sonido sin **Usar como salida predeterminada de Windows mientras hay conexión**.
- Al iniciarse la transmisión, los auriculares toman el volumen de Windows. Al detenerse, el dispositivo recupera el volumen que tenía antes.
- El audio se captura antes de aplicar el volumen de Windows, así que se reduce una sola vez, en los auriculares.
- Si el volumen sincronizado también cambia el audio capturado, el volumen se aplica dos veces. En ese caso, desactive la sincronización (consulte [Aplicaciones de efectos para todo el sistema](#effects-apps)).
- El silencio no se sincroniza: silenciar el dispositivo de salida deja el PC en silencio, pero no silencia los auriculares.
- Las versiones anteriores permitían que un dispositivo siguiera el volumen de otro dispositivo de salida (en el modo de desarrollador). Esa opción ya no se usa.

### Botones de los auriculares {#headphone-buttons}

Los controles de reproducir/pausar, pista siguiente y pista anterior de los auriculares controlan la reproducción en el PC durante la transmisión. Pueden ser botones o gestos táctiles, p. ej. un doble toque en los WH-1000XM4. BlueCaster los pasa a Windows como teclas multimedia, que llegan a la aplicación que aparece en los controles multimedia de Windows (Spotify, un navegador, un reproductor...). También se pasa el control de detener.

- Reproducir y pausar actúan como la tecla Reproducir/Pausar de Windows. Así, un toque siempre alterna entre reproducir y pausar, aunque los auriculares tengan un estado desactualizado.
- BlueCaster indica a los auriculares si se está reproduciendo audio, según haya o no audio que capturar. Así, los auriculares que se pausan al quitárselos envían el comando correcto.
- El avance y el retroceso rápidos (mantener pulsado un botón) no tienen tecla multimedia en Windows y se ignoran.
- Los gestos de volumen cambian el volumen de los propios auriculares. Con **Sincronizar volumen de Windows**, el volumen de Windows sincronizado cambia con ellos (consulte [Volumen](#volume)).
- Para desactivar los botones, use **Dispositivos de audio > Controlar la reproducción con los botones del dispositivo de audio** (un interruptor para todos los dispositivos). Hágalo, por ejemplo, si otro programa también responde a las teclas multimedia y estas actúan dos veces.
- Los botones necesitan AVRCP en los auriculares, que tienen casi todos. Sin AVRCP, la transmisión funciona con normalidad, pero sin los botones.

### Aplicaciones de efectos para todo el sistema {#effects-apps}

Una aplicación de efectos para todo el sistema (un ecualizador, un potenciador de sonido, una aplicación de sonido envolvente virtual, ...) suele instalar su propio dispositivo de salida virtual. Las demás aplicaciones reproducen en ese dispositivo. La aplicación de efectos procesa el audio y reproduce el resultado en el dispositivo de salida que elija en ella.

El modo de BlueCaster que elija determina si los auriculares reciben los efectos:

| Configuración | Qué llega a los auriculares |
|:--------------|:----------------------------|
| Dispositivo virtual: el dispositivo virtual propio de la aplicación de efectos | El audio **antes** de los efectos: lo que las aplicaciones envían a la aplicación de efectos |
| Aplicación: la aplicación de efectos | El audio **después** de los efectos: lo que reproduce la aplicación de efectos (recomendado) |
| Dispositivo virtual: el dispositivo de salida de la aplicación de efectos (p. ej., VB-CABLE configurado como su salida) | El audio después de los efectos (para versiones de Windows sin modo Aplicación) |

En el modo Aplicación, el dispositivo de salida de la aplicación de efectos puede ser cualquiera. BlueCaster toma lo que reproduce la aplicación, no lo que reproduce el dispositivo, así que el dispositivo solo sirve de destino para el audio.

- Para que el PC no reproduzca el audio al mismo tiempo, elija una salida que nadie escuche (p. ej., el audio HDMI de un monitor) o silencie el volumen general de ese dispositivo.
- Un dispositivo virtual como VB-CABLE también sirve como destino silencioso, pero no es imprescindible.
- El dispositivo debe estar habilitado y conectado.

Si el dispositivo virtual propio de la aplicación de efectos es el dispositivo de salida predeterminado de Windows, su volumen también reduce lo que recibe la aplicación de efectos. Con **Sincronizar volumen de Windows** activado, un cambio de volumen se aplica entonces dos veces: en la entrada de la aplicación de efectos y en los auriculares. Desactive la sincronización y use el volumen de los auriculares o el control deslizante **Volumen**.

#### Por qué BlueCaster no tiene su propio dispositivo de salida virtual {#no-virtual-device}

Para que los auriculares Bluetooth aparezcan en la lista de dispositivos de salida de Windows, donde una aplicación de efectos podría seleccionarlos directamente, haría falta un controlador de audio en modo kernel. BlueCaster no incluye ninguno:

- Escribir y mantener un controlador de audio de kernel es un trabajo enorme, y un error en él puede bloquear Windows (pantalla azul).
- Windows 10 y 11 solo cargan controladores firmados por Microsoft. Esa firma requiere un certificado de firma de código EV (varios cientos de dólares estadounidenses al año) y una cuenta de Microsoft Partner Center, que normalmente se registra a nombre de una empresa.
- La única forma de evitar la firma es el modo de firma de prueba de Windows, que reduce la seguridad del sistema y hace que fallen algunos programas (p. ej., juegos con antitrampas). BlueCaster no va a depender de él.

El modo Aplicación, o un dispositivo virtual gratuito como VB-CABLE, cubre el mismo caso.

## Comparación de códecs

| Códec | Ideal para | Inconveniente |
|:------|:-----------|:--------------|
| LHDC V5 | La tasa de bits y la frecuencia de muestreo más altas (hasta 1000 kbps, 192 kHz) | Pocos dispositivos; necesita una conexión estable |
| LDAC (HQ) | Máxima calidad de audio en muchos dispositivos Sony y orientados a Android | Mayor latencia; necesita una conexión estable |
| LDAC (ABR) | Calidad + estabilidad | La tasa de bits varía con la conexión |
| aptX Adaptive | Alta calidad con un modo de baja latencia, en dispositivos con chip Qualcomm | La tasa de bits varía con el enlace |
| Opus | Eficiente, buena calidad a 256 kbps | Pocos receptores (Opus A2DP de Android, PipeWire) |
| aptX HD | Alta calidad, compatible con más dispositivos | 576 kbps fijos |
| aptX | La mayor compatibilidad entre dispositivos aptX | 16 bits, 352/384 kbps |
| aptX LL | Juegos, vídeo (baja latencia) | Menor calidad de audio (16 bits) |
| AAC | Dispositivos Apple, buena eficiencia | Calidad moderada |
| SBC XQ | Mucho mejor que SBC en cualquier dispositivo cuyo SBC lo permita | Necesita canal dual y bitpool ≥ 29; ~385-552 kbps |
| SBC | Máxima compatibilidad | La menor calidad de audio |

La pantalla **Códecs** muestra esta misma comparación con tres barras en cada tarjeta de códec.

## Familia aptX y aptX Adaptive {#aptx-compatibility}

BlueCaster admite tres códecs aptX codificados con [libopenaptx](https://github.com/pali/libopenaptx) y aptX Adaptive, codificado con el codificador de [AKS-Logic/aptx-adaptive-linux](https://github.com/AKS-Logic/aptx-adaptive-linux).

{: .warning }
**aptX HD y aptX Low Latency** siguen las implementaciones de Android / PipeWire y superan las pruebas de ida y vuelta de codificación/decodificación, pero aún no se han verificado con auriculares reales.

{: .note }
**¿Solo necesita aptX clásico?** Windows 10 ya admite aptX clásico en su pila Bluetooth integrada (pero no aptX HD, aptX LL ni aptX Adaptive), así que para ese códec no necesita BlueCaster. BlueCaster es útil sobre todo para LDAC, aptX HD y aptX Low Latency.

| Códec | Vendor ID / Codec ID | Encabezado RTP | Estado |
|:------|:---------------------|:---------------|:-------|
| aptX Adaptive | 0x000000D7 / 0x00AD | Sí | Compatible (265-427 kbps, 48 / 96 kHz, 24 bits) |
| aptX HD | 0x000000D7 / 0x0024 | Sí | Compatible (576 kbps, entrada de 24 bits) |
| aptX | 0x0000004F / 0x0001 | No | Compatible (352/384 kbps a 44,1/48 kHz) |
| aptX Low Latency | 0x0000000A o 0x000000D7 / 0x0002 | No | Compatible (352 kbps) |

### aptX Adaptive {#aptx-adaptive}

{: .note }
**aptX Adaptive está confirmado con auriculares reales a 48 kHz:** un usuario transmitió a unos EarFun Air Pro 4+ con la versión 2.0.2-beta.6 sin cortes ni tirones, con la misma estabilidad que el aptX clásico ([#86](https://github.com/SeiyaFunaokaJP/BlueCaster/issues/86)). 96 kHz (Alta, 646 kbps) también está confirmado con auriculares reales ([#86](https://github.com/SeiyaFunaokaJP/BlueCaster/issues/86)). [Se agradecen los informes](https://github.com/SeiyaFunaokaJP/BlueCaster/issues/11).

- **Cómo elegirlo**: Automático elige aptX Adaptive cuando los auriculares no ofrecen LHDC V5 ni LDAC. También puede elegir **aptX Adaptive** en **Códecs** o usar `-c aptxad`.
- **Formato**: 48 kHz estéreo, 24 bits. Una solicitud de 44,1 kHz se captura a 48 kHz. Automático, también con la selección automática, transmite a 48 kHz.
- **96 kHz**: solo en Alta, nunca en Baja latencia. BlueCaster usa 96 kHz si lo elige en los ajustes del códec (CLI `--rate 96000`) y los auriculares son un receptor R2 que lo anuncia (aptX Adaptive R2). Solo entonces lo ofrecen los ajustes.
- **Auriculares**: receptores R1 (sin extensión de capacidades, p. ej. B&W Px7 S2e) y receptores R2 (flujo de bits R2).

| Calidad (**...** / `-q`) | Receptores R1 | Receptores R2 | Paquetes |
|:-------------------------|:--------------|:--------------|:---------|
| Alta (`hq`) | 427 kbps | 427 kbps | 12 ms, 656 bytes |
| Baja latencia (`ll`) | 265 kbps | 270 kbps | 10 ms, 348 bytes |

- `ll` solo lo usa aptX Adaptive. Los demás códecs lo tratan como Alta.
- Los niveles Estándar y Móvil (R1 364 / 318 kbps, R2 270 / 204 kbps) ya no se ofrecen como calidades. Un dispositivo guardado con uno de ellos, y `-q sq` / `-q mq`, funcionan en Alta. ABR sigue pasando por ellos.

**ABR** (ajuste **ABR** del códec, CLI `-a`):

- En Alta, la tasa de bits baja un nivel (a Estándar y después a Móvil, no más abajo) mientras la cola de envío tiene 3 o más paquetes, como máximo cada ~0,5 s.
- La tasa de bits vuelve a subir un nivel (hasta Alta) tras ~3 s con un paquete en cola como máximo.
- Baja latencia no tiene ABR.

<details markdown="1">
<summary>Codificador y pruebas</summary>

- El codificador es el codificador aptX Adaptive escrito íntegramente en Rust de [AKS-Logic/aptx-adaptive-linux](https://github.com/AKS-Logic/aptx-adaptive-linux) (MIT).
- El proyecto original lo describe como una reimplementación en sala limpia cuyas tablas numéricas se reconstruyeron a partir de binarios de Qualcomm distribuidos y obtenidos legalmente, y de capturas por aire. No incluye código, SDK ni binarios de Qualcomm (consulte [Licencias](licenses)).
- aptX Adaptive supera las pruebas unitarias, el conjunto de pruebas bit a bit del proyecto original y la prueba de extremo a extremo con el receptor Bluetooth virtual (`tools/emu`).
- La prueba de extremo a extremo comprueba el encabezado RTP, el tamaño de los paquetes y los tipos de trama. El audio no se decodifica, porque no existe ningún decodificador abierto.
- Según el proyecto original, funciona en Linux / PipeWire con Bose QuietComfort Ultra (1.ª generación) y B&W Px7 S2e a 48 kHz, en Alta y en Baja latencia.

</details>

### No hay «recurso» de aptX Adaptive a aptX

Cuando BlueCaster se conecta, los auriculares anuncian una **lista de códecs** (extremos de transmisión AVDTP). BlueCaster elige un códec de esa lista. aptX Adaptive y aptX clásico son entradas distintas de la lista, así que dentro del códec no hay ningún «recurso» de uno a otro:

- **Los auriculares también ofrecen aptX clásico** -- Muchos auriculares aptX Adaptive lo ofrecen, porque Qualcomm promociona aptX Adaptive como compatible con aptX / aptX HD. Automático elige aptX Adaptive, que está por encima de aptX HD y aptX (consulte [Selección automática](#auto-select)). aptX clásico se usa si usted lo elige, como un códec independiente de la lista de los auriculares, no como un modo reducido de aptX Adaptive.
- **Los auriculares solo ofrecen aptX Adaptive** (sin aptX clásico, aptX HD ni aptX LL) -- si elige aptX, BlueCaster pasa al mejor códec que ofrezcan (según el orden del dispositivo en la pantalla **Códecs**), normalmente el propio aptX Adaptive.

### El códec seleccionado no está disponible {#codec-fallback}

Cuando solicita un códec concreto que los auriculares no ofrecen:

| Dónde | Comportamiento |
|:------|:---------------|
| Aplicación (**Códecs**, selección automática desactivada) | Se conecta con el primer códec del orden del dispositivo que ofrezcan los auriculares, como haría Automático. La insignia del códec indica brevemente qué códec se usa en su lugar y por qué |
| CLI (`-c <codec>`) | Se detiene con un error («El dispositivo no admite ...»). Si solicitó aptX, aptX HD o aptX LL y los auriculares solo ofrecen aptX Adaptive, el mensaje lo indica. Añada `--fallback` para recurrir a otro códec como hace la aplicación, o use `-c auto` |

En la aplicación:

- El orden del dispositivo es el orden de prioridad de Automático, salvo que haya arrastrado las tarjetas.
- Por ejemplo, si eligió Opus y los auriculares ofrecen aptX Adaptive, aptX, AAC y SBC, BlueCaster usa aptX Adaptive, no aptX (el siguiente por debajo de Opus). Si arrastró SBC XQ al primer puesto, usa SBC XQ.
- Esto se aplica a un códec elegido mientras los auriculares lo ofrecían. La pantalla **Códecs** muestra entonces como elegido el códec en uso.
- Una tarjeta elegida cuando los auriculares no la ofrecían (en su última conexión) se pide de todos modos, sin recurrir a otro códec. Si la rechazan, la conexión se detiene con un error.

```mermaid
---
config:
  flowchart:
    wrappingWidth: 480
    rankSpacing: 30
---
flowchart TD
    q{"¿Ofrecen los auriculares<br>el códec elegido?"}
    q -->|"Sí"| use["Se conecta con él"]
    q -->|"No"| how{"¿Cómo se eligió?"}
    how -->|"Aplicación: tarjeta<br>elegida cuando<br>se ofrecía"| fb["Primer códec ofrecido<br>en el orden del dispositivo,<br>como Automático; la insignia<br>del códec indica el motivo"]
    how -->|"Aplicación: tarjeta<br>elegida cuando<br>no se ofrecía"| force["Se pide igualmente;<br>error si se rechaza"]
    how -->|"CLI: -c"| cli["Error<br>(--fallback: como la aplicación)"]
```

<details markdown="1">
<summary>Versiones anteriores</summary>

- Las versiones anteriores tenían en su lugar la opción **Usar otro códec compatible si este no está disponible**. Ahora BlueCaster siempre recurre a otro códec.
- Algunas versiones preliminares de 2.0.2 pasaban al códec siguiente por debajo del elegido, en lugar de al mejor.

</details>

### Falta un códec mientras los auriculares están conectados a otro dispositivo {#sep-in-use}

Puede faltar un códec porque los auriculares también están conectados a un teléfono o a otro PC.

- Los auriculares ofrecen cada códec en un extremo de transmisión (SEP).
- En una conexión doble (multipunto), un extremo que está transmitiendo al teléfono o al PC aparece como **en uso**. Su códec no se puede usar hasta que esa transmisión se detenga.
- Además, algunos auriculares solo ofrecen códecs de alta resolución (LDAC, L2HC, ...) mientras hay un único dispositivo conectado.

En ese caso, BlueCaster registra:

```
remote SEP 6: sink audio, IN USE (codec not queried)
remote SEPs in use by another connection: 1 of 6 audio sink SEP(s); ...
capability discovery complete (LDAC=false ... , 1 of 6 audio sink SEP(s) in use)
```

El error indica que hay extremos en uso por otro dispositivo. Para solucionarlo:

1. Desconecte los auriculares del teléfono o del PC, o desactive la conexión doble en la aplicación de los auriculares.
2. Vuelva a conectarlos.

- Un PC cuyo Bluetooth integrado siga emparejado con los auriculares también cuenta como otro dispositivo.
- Los auriculares Sony como los WH-1000XM4 no ofrecen LDAC mientras **Conectar a 2 dispositivos simultáneamente** (multipunto) está activado. Desactívelo en la aplicación Sony Sound Connect y vuelva a conectar los auriculares.
- Algunos modelos, como los WH-1000XM6, admiten LDAC junto con multipunto.
- La aplicación de los auriculares (batería, cancelación de ruido, ecualizador) necesita su propio enlace con los auriculares, desde el teléfono o desde el Bluetooth integrado de este PC. Mientras ese enlace está activo, los auriculares están en conexión doble, y los cambios de códec en BlueCaster pueden tardar más o fallar. Desconecte el teléfono o cierre la aplicación antes de cambiar de códec.
- [EncoDeck](works-with), en cambio, controla los auriculares a través del propio enlace de BlueCaster, así que no añade una segunda conexión.

### Frecuencia de muestreo

- aptX, aptX HD y aptX LL solo admiten 44,1 kHz y 48 kHz.
- aptX Adaptive admite 48 kHz, o 96 kHz si lo elige y los auriculares lo anuncian.
- BlueCaster elige una de las frecuencias que anuncian los auriculares (48 kHz en Automático; si no, 44,1 kHz) y deja que WASAPI remuestree la captura.
- No necesita cambiar la configuración de sonido de Windows para aptX.

### Comprobar qué ofrecen sus auriculares

1. Conecte los auriculares.
2. Abra **Diagnóstico** y escriba `remote` en el filtro del registro.

Las mismas líneas están en los archivos de registro de la carpeta de configuración (`%APPDATA%\BlueCaster\logs\<YYYY-MM-DD>\core.log`). En el modo CLI se muestran en la consola.

{: .note }
Los archivos de registro no ocultan nada. Revíselos antes de adjuntar uno a un informe.

Las líneas de capacidades muestran exactamente qué códecs anuncian los auriculares:

```
remote supports aptX (SEID ..., [...])
remote supports aptX Adaptive (SEID ..., [...])
remote vendor codec 0x........./0x.... (SEID ...) - unsupported
capability discovery complete (LDAC=false aptX HD=false aptX LL=false aptX=true aptX Adaptive=true SBC=true SBC XQ=true AAC=true LHDC V5=false Opus=false Opus 05=false FastStream=false)
```

- `aptX=true` -- aptX clásico está disponible (aunque también aparezca `aptX Adaptive=true`); Automático lo usa.
- `aptX=false`, `aptX HD=false`, `aptX LL=false` con `aptX Adaptive=true` -- los auriculares solo ofrecen aptX Adaptive; elija aptX Adaptive, o Automático, AAC o SBC.
- `aptX Adaptive=true [not usable]` -- los auriculares ofrecen aptX Adaptive sin 48 kHz estéreo, que BlueCaster necesita.
- `remote vendor codec ... - unsupported` -- otro códec de fabricante que BlueCaster no implementa.

## Tamaño máximo del paquete multimedia (por dispositivo) {#max-packet}

**Tamaño máx. de paquete multimedia** fija el límite de datos de audio de cada paquete Bluetooth, de 679 a 1679 bytes. Los dispositivos de audio que necesitan otro valor pueden tener cada uno el suyo.

- Se ajusta en la pantalla **Desarrollador**, con un campo por dispositivo guardado, o con `--max-packet <bytes>` en el modo CLI.
- La pantalla Desarrollador aparece en el modo de desarrollador (**Configuración > Modo de desarrollador**). La mayoría de los usuarios nunca la necesita.
- El límite propio del dispositivo de audio (MTU) también se aplica siempre, y BlueCaster usa el menor de los dos.
- Los cambios se aplican a partir de la siguiente conexión.

**Se recomienda 1023 (predeterminado).**

- 1023 cabe en un paquete de banda base Bluetooth (3-DH5).
- Los valores mayores solo ahorran un 1-2 % de sobrecarga, y cada paquete perdido se lleva entonces más audio.
- 679 cabe en un paquete 2-DH5 y es el mínimo que acepta LDAC.

<details markdown="1">
<summary>Versiones anteriores</summary>

- El tamaño del paquete era antes un ajuste del perfil (en **Avanzado**). Cada dispositivo conserva el valor del perfil que se mantuvo para él (consulte [Códecs](#codecs)).
- Los perfiles guardados por la v1 anterior a la 1.1 toman el valor global que estaba configurado entonces.

</details>

## Verificar el flujo multimedia (bluecaster_decode) {#verify-stream}

La mayoría de los auriculares no pueden mostrar qué códec está en uso. Una captura HCI le permite comprobar lo que BlueCaster envió realmente.

### Grabar una captura {#hci-capture}

- **Diagnóstico > Iniciar captura HCI** / **Detener captura HCI** graba un registro de paquetes HCI: `hci_<date>_<time>.pklg`, en la raíz de la carpeta de configuración.
- El registro contiene la negociación del códec y todos los paquetes multimedia enviados.
- En el modo CLI, `--hci-capture <file.pklg>` graba toda la ejecución.
- Puede iniciar una captura antes de conectar o durante la transmisión.
- Si la inicia durante una conexión, BlueCaster escribe primero los paquetes de establecimiento de la conexión que tiene guardados (establecimiento del canal L2CAP y señalización AVDTP, incluida la negociación del códec). Así, el archivo se puede analizar igualmente.
- Diagnóstico muestra la ruta del archivo mientras graba y después de detener la captura.

{: .warning }
Con LDAC a 990 kbps, una captura crece unos 0,5 GB por hora. Capture solo el tiempo que necesite.

### Comprobar una captura {#check-capture}

Abra la captura en Wireshark o compruébela con la herramienta para desarrolladores `bluecaster_decode` (se compila desde el código fuente; consulte [Compilación](building)):

```
bluecaster_decode "%APPDATA%\BlueCaster\hci_20260925_120000.pklg" -o C:\temp\check
```

La herramienta sigue la señalización AVDTP (SET_CONFIGURATION / RECONFIGURE y si los auriculares la aceptaron). Extrae los paquetes multimedia que envió BlueCaster y los compara con la configuración negociada:

| Códec | Qué se comprueba | Salida |
|:------|:-----------------|:-------|
| SBC, SBC XQ, FastStream, AAC, aptX, aptX HD, aptX LL, Opus, Opus 05 | Decodificación completa con los decodificadores de referencia; parámetros de trama frente a la configuración; número de tramas en el encabezado de la carga útil multimedia | `<prefix>.<n>.<codec>.wav` para escuchar |
| LDAC | Solo los encabezados de trama (palabra de sincronización, frecuencia de muestreo, modo de canal, longitud de trama), número de tramas, tasa de bits. No existe ningún decodificador LDAC de código abierto | Solo informe |
| LHDC V5 | Solo los encabezados de trama (número de tramas en el encabezado de la carga útil multimedia, números de secuencia), tasa de bits. No existe ningún decodificador de código abierto | Solo informe |
| aptX Adaptive | Solo su propio encabezado RTP (marca de tiempo por número de muestras, modo de latencia) y el encabezado de paquete del códec. No existe ningún decodificador de código abierto | Solo informe |

- `bluecaster_decode --le-audio` hace lo mismo con una captura de LE Audio (LC3 sobre CIS).
- Para cada flujo, la herramienta también informa de los saltos en la secuencia RTP, de la velocidad a la que avanza la marca de tiempo RTP, de la tasa de bits y de cuántos paquetes ACL indicó el controlador Bluetooth como completados.
- La última línea es `RESULT: OK` o `RESULT: PROBLEMS FOUND` (código de salida 0 o 1).

{: .note }
Esto muestra lo que envió BlueCaster y que es válido para el códec negociado. Como un receptor solo puede decodificar el códec negociado, si los auriculares suenan bien y el informe no tiene errores, es una prueba sólida de que el códec se está usando de verdad.

## Calidad del enlace y AFH {#link-quality}

**Diagnóstico > Calidad del enlace** muestra lo que envía BlueCaster durante la transmisión. Inicio y el panel desplegable de la bandeja lo resumen como Buena, Aceptable o Mala, o como PC ocupado cuando el enlace está bien pero el PC ha perdido audio.

- la tasa de bits real
- los paquetes enviados
- los paquetes descartados antes del envío: esperaron demasiado en la cola de envío porque el enlace de radio no daba abasto
- el audio perdido en la captura: el PC se quedó atrás
- la cola de envío
- el tiempo de radio usado
- **Señal respecto al ideal**: el RSSI de la conexión respecto al rango de recepción óptimo del controlador (0 = bien, negativo = demasiado débil). No es un nivel absoluto. Por debajo del rango, se añade el valor máximo que puede tener el nivel real, en dBm.
- AFH: en cuántos de los 79 canales Bluetooth salta el enlace

El propio Windows también puede saltarse audio antes de que lo reciba BlueCaster, cuando su motor de audio sufre un fallo puntual (mucha carga, u otro software de audio que lo retrasa). **Copiar diagnóstico** cuenta esos huecos, y el audio que se perdió en ellos, aparte de PC ocupado y de la radio. Un corte contado ahí no es culpa del enlace.

### Evitar canales Wi-Fi {#avoid-wifi}

Bluetooth evita automáticamente los canales ocupados (AFH), pero solo detecta el Wi-Fi a través de los errores. Por eso, en cada conexión, BlueCaster indica además a su controlador qué canales debe evitar (clasificación de canales AFH del host):

| AFH | Canales evitados |
|:----|:-----------------|
| Automático (predeterminado) | Solo el canal Wi-Fi de 2,4 GHz al que está conectado este PC, que se vuelve a comprobar cada 30 segundos mientras hay conexión. Ninguno si el PC no está en una red Wi-Fi de 2,4 GHz (desconectado, en 5 GHz o por cable). Automático solo lee el número de canal, que no requiere permiso de ubicación. Un canal de 6 GHz numerado del 1 al 14 cuenta como de 2,4 GHz |
| Desactivado | Ninguno: decide el AFH propio del controlador |
| Manual, p. ej. `6,11` | Estos canales Wi-Fi (1 a 14) |

- Automático deja al AFH del controlador las redes que el PC solo detecta. Evitar el canal ocupado de un vecino resta 22 MHz a los saltos de frecuencia y puede empeorar el enlace en lugar de mejorarlo. Si aun así quiere evitar un canal así, escríbalo en Manual.
- Siempre quedan en uso al menos 20 canales Bluetooth.
- Puede configurarlo en la pantalla **Adaptador**, con `"afh"` en `settings.json` (carpeta de configuración) o con `--afh` en el modo CLI.
- La línea de radio muestra qué canales Wi-Fi se evitan.
- Si evitar canales ayuda o no depende de su entorno. Mídalo con la prueba con receptor par.

### La pestaña Radio {#radio-tab}

**Diagnóstico > Radio** dibuja el mapa de canales que el adaptador indica para el enlace (Read AFH Channel Map). Así puede ver dónde encuentra interferencias el enlace, incluso en un PC sin Wi-Fi.

- Los canales en rojo son los que el AFH del propio adaptador ha dejado fuera.
- Cuando la mayor parte de un canal Wi-Fi está en rojo, la pestaña indica ese canal.
- Los canales que BlueCaster pidió al adaptador que evitara (con Automático o Manual, véase más arriba) aparecen con un contorno.

En el modo de desarrollador, **Escanear** pide a Windows un nuevo escaneo Wi-Fi y dibuja cada red de 2,4 GHz sobre la banda, más alta cuanto más fuerte es.

- En Windows 11 24H2 y versiones posteriores, la lista cuenta como datos de ubicación. Windows puede pedir acceso a la ubicación y, si **Permitir que las aplicaciones de escritorio accedan a la ubicación** está desactivado, Windows no devuelve ninguna lista.
- El escaneo no cambia AFH: Automático sigue evitando solo el canal del propio PC (el motivo se explica [más arriba](#avoid-wifi)).

### Combinado {#afh-blend}

En el modo de desarrollador, **Evitar canales Wi-Fi** ofrece además **Combinado**, con **Suave**, **Medio** o **Estricto**. Combinado evita lo mismo que Automático y, además, los canales Bluetooth en los que dos señales indican interferencias:

- Las redes Wi-Fi que se detectan a menos de 11 MHz. Cuentan a partir de -90 dBm, y por completo a -50 dBm.
- La frecuencia con la que el propio adaptador ha dejado fuera el canal en sus mapas de canales recientes.

| Ajuste | Canales que siempre quedan en uso (de 79) |
|:-------|:------------------------------------------|
| **Suave** | 56 |
| **Medio** | 48 |
| **Estricto** | 40 |

- Cuanto más estricto es el ajuste, antes se evita un canal y menos canales quedan siempre en uso.
- Con Suave o Medio, una red fuerte no basta por sí sola si el adaptador sigue usando el canal sin problemas.
- Mientras Combinado está activo, BlueCaster busca redes Wi-Fi cada 2 minutos. La búsqueda requiere acceso a la ubicación, igual que **Escanear**. Sin ese acceso, decide solo el mapa del adaptador.
- Sin el modo de desarrollador, Combinado funciona como Automático.
- En `settings.json` y con `--afh`, los valores son `blend-mild`, `blend-medium` y `blend-strong`.

{: .warning }
Combinado aún no se ha medido con adaptadores reales y puede empeorar el enlace respecto a Automático. Compárelo con la [prueba con receptor par](#receiver) antes de quedarse con él.

## Latencia {#latency}

El sonido que oye va por detrás del PC según la suma de varios retardos. La mayor parte está en el dispositivo de audio.

| Dónde | Retardo |
|:------|:--------|
| PC: motor de audio | Período de 10 ms |
| PC: codificador | Rondas de 10 ms |
| PC: tramas del códec | Las tramas propias del códec: las 1024 muestras de AAC son 21 ms; los paquetes de LDAC, unos 5 ms |
| PC: cola de envío | Se mantiene casi vacía con un buen enlace (**Diagnóstico > Calidad del enlace** la muestra) |
| Dispositivo de audio | Almacena el flujo en un búfer antes de reproducirlo, para superar los cortes de radio. Almacena más con las tasas de bits de LDAC y LHDC V5 |

La parte del dispositivo de audio es la misma sea cual sea el emisor del audio, incluido un teléfono.

### Retardo informado y sincronización labial {#lip-sync}

- Si un dispositivo admite Delay Reporting, comunica su retardo a BlueCaster una vez establecido el flujo, y de nuevo cada vez que el retardo cambia.
- **Diagnóstico > Calidad del enlace** muestra el retardo como **Retardo del dispositivo (informado)**, y **Copiar diagnóstico** lo incluye. Un dispositivo sin Delay Reporting muestra un guion.
- Android usa ese mismo informe para retrasar el vídeo y mantenerlo sincronizado con el sonido. El audio Bluetooth propio de Windows hace lo mismo.
- Con BlueCaster, las aplicaciones reproducen el sonido en un cable virtual u otro dispositivo de salida, que no conoce el retardo de los auriculares. Por eso, un reproductor de vídeo muestra la imagen adelantada respecto al sonido en ese retardo.
- La mayoría de los reproductores pueden retrasar el audio o el vídeo una cantidad fija (un ajuste de desfase o retardo de audio). Ajústelo al retardo informado, o pruebe valores hasta que la sincronización labial sea correcta.
- Con los juegos no se puede corregir así. Una tasa de bits más baja permite que algunos dispositivos almacenen menos: LDAC Media o Baja, un códec con tramas más pequeñas, aptX Adaptive LL, aptX LL.

### Límite de la cola de envío {#send-queue-limit}

El **Límite de la cola de envío** del modo de desarrollador (**Desarrollador > Ajustes de códec**) limita cuánto tiempo puede esperar un paquete antes de descartarse.

- El límite no añade retardo por sí mismo, y con un buen enlace ningún paquete se acerca a él.
- El límite solo importa cuando la radio se detiene. Entonces, un límite más corto cambia un corte en el sonido por menos retardo después.

## Prueba con receptor par (tools/linux_sink) {#receiver}

La vista de calidad del enlace muestra lo que envía BlueCaster. Para ver lo que llega realmente, ejecute `tools/linux_sink/bluecaster_sink.py` en un segundo PC con Linux.

- El receptor controla directamente el adaptador Bluetooth normal de ese PC (sirve el integrado; usa Bumble sobre el canal de usuario HCI).
- Funciona como receptor A2DP para todos los códecs, LDAC incluido.
- Mide cada paquete multimedia que llega y ofrece las estadísticas por la red.

### Desde la línea de comandos {#receiver-cli}

1. Copie la carpeta `tools/linux_sink` al PC con Linux. Basta con esa carpeta.
2. En el PC con Linux, ejecute:

   ```bash
   sh setup.sh      # una vez: bibliotecas de decodificación, entorno de Python (Ubuntu / Debian, Python 3.11+)
   sudo sh run.sh   # iniciar el receptor (root: toma el control del adaptador Bluetooth)
   ```

3. En el PC con Windows, cierre BlueCaster (bandeja > **Salir**) y ejecute:

   ```bash
   bluecaster-core.exe --cli --remote-sink auto -c ldac --test-tone
   ```

- `--remote-sink auto` busca el receptor en la red local y transmite a su adaptador Bluetooth, salvo que `-d` indique otro dispositivo.
- `--remote-sink <host[:port]>` indica el receptor en lugar de buscarlo.
- Sin `--test-tone`, la prueba envía el audio del sistema.
- Las estadísticas del receptor se muestran cada 5 segundos y al final:
  - tasa de bits
  - paquetes perdidos y tardíos (números de secuencia RTP)
  - jitter y huecos
  - cortes y saltos de un búfer de reproducción simulado
  - errores de flujo / decodificación
  - el RSSI en el receptor, respecto a su rango de recepción óptimo: 0 = bien, negativo = demasiado débil

### Desde la ventana {#receiver-window}

No hace falta cerrar nada antes: la ventana usa el BlueCaster que ya está en ejecución.

1. Con **Configuración > Modo de desarrollador** activado, abra **Desarrollador > Prueba con receptor par**.
2. Deje **Receptor** vacío para buscar el receptor en la red local, o escriba su dirección. **Conectar** se conecta a sus estadísticas.
3. Elija el códec, sus ajustes y la fuente (**Tono de prueba** o **Audio del sistema**). Si hace falta, ajuste la MTU de L2CAP y el búfer de reproducción que ofrece el receptor.
4. Haga clic en **Iniciar**. La prueba comprueba cada paso y muestra lo que envió este PC junto a lo que contó el receptor.

### Interpretar los resultados {#receiver-results}

- Ambos lados cuentan los paquetes de un flujo desde su primer paquete, así que se pueden comparar los paquetes enviados y los recibidos: los recuentos deberían coincidir.
- Bluetooth retransmite dentro de los controladores los paquetes de radio perdidos, y BlueCaster no abandona un paquete mientras el enlace está activo. Por eso, un enlace de radio deficiente se manifiesta como huecos, jitter y cortes en el receptor, no como paquetes perdidos.
- Cuando el enlace no da abasto, el lado emisor descarta paquetes antes de enviarlos.
- Ninguno de los dos lados ve con qué frecuencia retransmiten los controladores.
- Los contactos fallidos del adaptador solo cuentan los paquetes que abandonó. Normalmente se quedan en 0, porque BlueCaster no abandona paquetes.

Notas:

- Mientras la herramienta se ejecuta, la pila Bluetooth de ese PC no puede usar el adaptador del receptor.
- La búsqueda usa una difusión UDP en el puerto 51201, así que ambos PC deben estar en el mismo segmento de red. Si no, escriba la dirección.
- Consulte `tools/linux_sink/README.md` para ver todas las opciones y el protocolo de estadísticas.

## Servicios y claves de emparejamiento {#shared-pairing}

Un dispositivo guardado tiene una etiqueta **Servicios** en **Dispositivos de audio**.

- En una entrada LE Audio, la etiqueta muestra los servicios GATT que tenía el dispositivo en su última conexión, sin claves.
- En un dispositivo clásico, la etiqueta abre las claves de emparejamiento (solo en el modo de desarrollador) y la lista de servicios.

### Claves de emparejamiento {#pairing-keys}

En el modo de desarrollador, la sección **Claves de emparejamiento** aparece primero, plegada hasta que haga clic en ella. Es una tabla de **Nombre** / **Valor** como la de los servicios:

| Nombre | Valor |
|:-------|:------|
| **Link Key** | La clave de enlace que BlueCaster guarda para el dispositivo, y su tipo |
| **Long Term Key (LTK)** | La clave LE del dispositivo, con su tamaño (p. ej. *Tamaño de clave 16*) |
| **Identity Resolving Key (IRK)** | La otra clave LE del dispositivo |

De dónde vienen las claves LE:

- Las claves LE se obtienen a partir de la clave de enlace. BlueCaster se las pide al dispositivo justo después de emparejarlo, o en la siguiente conexión si se emparejó antes (una vez por dispositivo cada vez que se inicia Bluetooth).
- Ambos lados derivan la Long Term Key de la clave de enlace (derivación de claves entre transportes), y el dispositivo envía su Identity Resolving Key.
- Solo los dispositivos compatibles proporcionan las claves LE, y solo en una conexión que dirige BlueCaster (normalmente una que abrió él). No hace falta que LE Audio esté activado.
- Una clave que BlueCaster no tiene aparece como **No disponible**, nunca con un valor inventado.
- Si faltan las claves LE, una línea debajo de las claves explica el motivo: aún no se han pedido (BlueCaster solo las pide en una conexión que abre él) o la respuesta del dispositivo (no puede proporcionarlas, las rechazó, no respondió).

Copiar claves:

- Las claves se muestran en el orden de bytes en que las envía Bluetooth (primero el byte menos significativo).
- El botón de copiar junto a una clave la copia. Por ejemplo, así puede dar a otro sistema del mismo PC el mismo emparejamiento con el mismo adaptador.

{: .warning }
Cualquiera que tenga estas claves puede hacerse pasar por el dispositivo. No las comparta.

### Servicios {#services}

- Debajo de las claves (o sin ellas, fuera del modo de desarrollador), la etiqueta muestra los servicios que ofrece el dispositivo, en una tabla de **Nombre** / **GUID**.
- **Nombre** es el nombre Bluetooth o, si no lo hay, el del propio dispositivo o, si no, el nombre conocido de un fabricante, como Qualcomm GAIA o Google Fast Pair. Si no hay ninguno, aparece **Servicio desconocido**.
- La lista se consulta mientras el dispositivo está conectado. Si no lo está, se muestra la lista de su última conexión.

### Importar emparejamientos de Windows {#import-pairings}

**Importar emparejamientos de Windows** toma las claves de enlace que el Bluetooth de Windows guardó para un adaptador antes de pasarlo a WinUSB. Así, los auriculares emparejados con Windows a través de ese adaptador se conectan a BlueCaster sin volver a emparejarlos.

- El botón está en el paso de dispositivos de la configuración inicial, para un adaptador con WinUSB. El botón aparece cuando Windows emparejó a través del adaptador un dispositivo que BlueCaster no ha guardado.
- La lista muestra esos dispositivos, todos marcados.
- Windows pide permiso de administrador, porque solo el sistema puede leer esas claves.
- Los auriculares importados se añaden a los dispositivos guardados con los nombres que conoce Windows, listos para conectarse.
- Las claves LE de un dispositivo (Long Term Key e Identity Resolving Key) se importan junto con su clave de enlace, para LE Audio.
- Un dispositivo para el que BlueCaster ya tiene clave conserva la suya. Ese dispositivo se emparejó con BlueCaster más tarde, así que la clave de Windows es la antigua.
- Las claves que Windows creó con otro adaptador, como el Bluetooth integrado del PC, no sirven, porque cada emparejamiento pertenece a la dirección del adaptador.
- Windows no guarda el tipo de las claves, así que una clave importada recibe el tipo 4.
- Un dispositivo que emparejó Windows no suele estar en modo de emparejamiento, así que la búsqueda no lo muestra. La importación toma el dispositivo sin necesidad del modo de emparejamiento.
- Si la búsqueda sí muestra el dispositivo, o escribe su dirección, **Añadir** (**Conectar** en la configuración inicial) avisa antes de que Windows lo emparejó. **Añadir de todos modos** lo vuelve a emparejar como un dispositivo nuevo.

## LE Audio (experimental) {#le-audio}

BlueCaster también puede transmitir a auriculares LE Audio (LC3 sobre flujos isócronos conectados, BAP unicast). Admite:

- el volumen de los auriculares (VCP)
- los botones multimedia (MCP)
- los dos auriculares de un par (CSIP)
- un modo de baja latencia para auriculares gaming (GMAP)

{: .warning }
LE Audio es **experimental** y se elige por dispositivo: solo se usa en la entrada LE Audio de un dispositivo. Se ha probado en un adaptador (MediaTek MT7925), con problemas conocidos, y con un emulador de Bluetooth, así que puede que no funcione con el suyo. Para el uso diario, use el A2DP clásico.

Qué se necesita:

- Un adaptador Bluetooth USB con **Bluetooth 5.2 o posterior que admita canales isócronos (ISO)**, con WinUSB asignado como para A2DP. Un adaptador sin ISO se rechaza con «adapter does not support LE Audio (no ISO buffers)».
- Auriculares compatibles con LE Audio (LC3). Algunos necesitan que se active antes LE Audio en su propia aplicación.

Cómo activarlo:

- LE Audio está desactivado de forma predeterminada y, por ahora, solo está disponible en el modo de desarrollador.
- En el modo de desarrollador, active **Usar LE Audio cuando esté disponible (experimental)** en **Adaptador**. El interruptor solo aparece si el adaptador admite LE Audio.
- Bluetooth se reinicia al cambiar el interruptor. Un dispositivo conectado se reconecta entonces al instante, por LE Audio o por su conexión clásica.

Cómo usarlo:

1. Ponga los auriculares en modo de emparejamiento y busque dispositivos en **Dispositivos de audio**.
   - Los dispositivos LE Audio llevan la etiqueta **LE Audio**, y un par de auriculares aparece como **Conjunto LE Audio**. Elija cualquiera de los dos: BlueCaster encuentra el otro.
   - Los auriculares que también admiten A2DP aparecen una sola vez. **Añadir** los guarda para ambos, y **Usar LE Audio cuando esté disponible (experimental)** decide cuál se conecta.
   - Si los auriculares lo admiten, basta con emparejarlos por uno de los dos. BlueCaster les pide sus claves LE tras un emparejamiento clásico.
2. En **Códecs**, el dispositivo tiene dos tarjetas:
   - **LC3** (la predeterminada): la mejor configuración LC3 que aceptan los auriculares.
   - **LC3 LL**: tramas LC3 más cortas, con los auriculares que admiten el rol de juego de GMAP. Los demás auriculares reciben la configuración multimedia en ambos casos.
   - **...** muestra la frecuencia y la tasa de bits durante la reproducción.
   - Solo se pueden capturar dispositivos de sonido y dispositivos virtuales.
3. **Origen de entrada**, en **Dispositivos de audio**, envía también el micrófono de los auriculares al PC. La reproducción usa entonces la frecuencia de muestreo del micrófono, normalmente 32 kHz (consulte [Dispositivos de audio](#audio-devices); `--headset-mic` en el modo CLI).
4. **Intercambiar izquierda y derecha**, en **Dispositivos de audio**, intercambia los dos canales.
5. Con un par de auriculares, **Un solo auricular en uso** establece lo que reproduce un auricular mientras el otro está en su estuche o fuera de alcance:
   - ambos canales mezclados (el valor predeterminado)
   - el canal izquierdo o el derecho
   - su propio lado (el auricular izquierdo reproduce el canal izquierdo)

Los ajustes de los pasos 4 y 5 se aplican durante la reproducción, sin reconectar.

En el modo CLI (`bluecaster-core.exe --cli -h` muestra todas las opciones de LE):

| Opción | Descripción |
|:-------|:------------|
| `--le-audio -d <dirección>` | Transmitir a un dispositivo LE Audio |
| `--le-device <dirección>` | Añadir otro dispositivo del grupo (el segundo auricular) |
| `--le-scan` | Mostrar los dispositivos LE Audio cercanos |
| `--le-low-latency` / `--le-preset <nombre>` | Elegir la configuración |

<details markdown="1">
<summary>Versiones anteriores</summary>

- Las versiones anteriores usaban LC3 LL de forma predeterminada y no lo guardaban al elegirlo. Un dispositivo que tenía LC3 LL empieza ahora con LC3.
- Un dispositivo configurado en LC3 lo conserva.

</details>

## Actualizaciones {#updates}

BlueCaster busca versiones nuevas en GitHub Releases, como máximo una vez al día.

- **Configuración > Buscar actualizaciones al iniciar** activa o desactiva la búsqueda.
- **Incluir versiones preliminares al buscar actualizaciones** ofrece también versiones beta.
- Cuando hay una versión nueva, un cuadro de diálogo muestra unas líneas sobre las novedades, con un enlace a las notas completas. Ofrece **Actualizar ahora** (**Abrir la página de descarga** en una copia portable) y **Más tarde**.
- **Más tarde** deja la actualización en Configuración hasta que salga la siguiente versión.

Configuración también ofrece la actualización:

| Copia | Botón | Qué ocurre |
|:------|:------|:-----------|
| Copia instalada | **Actualizar ahora** | Descarga la actualización firmada. Si hay un dispositivo de audio conectado, BlueCaster espera y la instala cuando el dispositivo se desconecta, así que una actualización nunca corta el audio. Después, BlueCaster se cierra, instala la nueva versión y se reinicia automáticamente |
| Copia portable (o una compilación sin firma de actualizaciones) | **Abrir la página de descarga** | Abre la página de la versión |

En el modo de desarrollador, **Desarrollador > Ajustes de la app > Incluir versiones alfa al buscar actualizaciones** ofrece también versiones alfa. Las alfas son compilaciones entre dos betas, por ejemplo con compatibilidad con chips nuevos, que salen más a menudo y se prueban menos. Fuera del modo de desarrollador no se ofrecen.

## Solución de problemas

Si el sonido se corta o se entrecorta, una conexión falla o la tasa de bits es menor de lo esperado, consulte **[Cortes y problemas de conexión](wireless)**. Esa página resume las causas que se encontraron en los informes recibidos hasta ahora y qué comprobar primero.

### La ventana indica que el núcleo no se está ejecutando

La ventana necesita `bluecaster-core.exe` en la misma carpeta y lo inicia automáticamente.

| Mensaje | Solución |
|:--------|:---------|
| «BlueCaster no pudo iniciarse» | Falta el núcleo o no se pudo iniciar. Reinstale BlueCaster o vuelva a extraer el zip portable |
| «Versiones distintas» | Los dos programas proceden de versiones distintas. Instale la misma versión de ambos (la última versión publicada lo consigue) |

### Falla la asignación o la restauración del controlador

- «Se rechazó la solicitud de administrador»: no se cambió el controlador. Vuelva a hacer clic en el botón y acepte la solicitud.
- «Error al cambiar el controlador»: consulte **Diagnóstico > Registro** para ver los detalles.
- «El adaptador no volvió a su controlador anterior»: si el adaptador se configuró con Zadig, es posible que Windows vuelva a elegir el paquete de controlador WinUSB de Zadig.
  1. En el Administrador de dispositivos, desinstale el adaptador (adaptador > Desinstalar el dispositivo) con «Intentar quitar el controlador de este dispositivo».
  2. Desconecte y vuelva a conectar el adaptador.
- «El controlador se restauró, pero Windows usa un solo adaptador Bluetooth a la vez»: otro adaptador Bluetooth (como el integrado del PC) está en uso en Windows. Para usar este en Windows en su lugar:
  1. Deshabilite el otro adaptador en el Administrador de dispositivos.
  2. Desconecte y vuelva a conectar este.
- Un dispositivo no se conecta en Windows después de que el adaptador vuelva a su controlador: quite el dispositivo en la configuración de Windows y vuelva a emparejarlo. BlueCaster solo pasa a Windows los emparejamientos de los dispositivos que Windows había emparejado a través de este adaptador, sin sus claves LE.

### El adaptador Bluetooth no responde {#adapter-no-answer}

Si el adaptador no responde a HCI Reset después de abrirlo, BlueCaster deja de esperar a los 5 segundos y lo abre una vez más. Si sigue sin responder, BlueCaster muestra «El adaptador Bluetooth no responde».

1. Desconecte el adaptador y vuelva a conectarlo.
2. Inténtelo de nuevo o haga clic en **Reiniciar Bluetooth**.

- No hace falta reiniciar BlueCaster: un inicio fallido libera el adaptador, y cada nuevo inicio lo vuelve a inicializar.
- Para evitar que un adaptador se quede bloqueado, BlueCaster restablece sus canalizaciones USB al abrirlo y envía HCI Reset al cerrarlo.

### Windows no puede leer el adaptador Bluetooth {#adapter-hung}

Si BlueCaster se detiene inesperadamente mientras el adaptador está en uso, el chip del adaptador puede bloquearse. Windows lo muestra entonces en el Administrador de dispositivos como «Dispositivo USB desconocido (error de solicitud de descriptor de dispositivo)», y BlueCaster muestra «Windows no puede leer el adaptador Bluetooth».

El chip solo se recupera cuando se queda sin alimentación:

- Un adaptador USB: desconéctelo y vuelva a conectarlo.
- Un adaptador integrado: mantenga pulsada **Mayús** mientras elige **Apagar** y vuelva a encender el PC. Al reiniciar, o al apagar con el Inicio rápido activado, el chip sigue recibiendo alimentación.

### Problemas de emparejamiento tras actualizar

BlueCaster empareja mediante SSP (Just Works) con **General Bonding**. Las claves de enlace se guardan, así que los auriculares pueden reconectarse sin volver a emparejarlos (la v2 lee las claves de enlace de la v1).

Si emparejó los auriculares con una compilación antigua de BlueCaster y ya no se conectan:

1. Elimine el emparejamiento de BlueCaster en los auriculares. Consulte en el manual de los auriculares cómo borrar la lista de emparejamientos.
2. Vuelva a emparejarlos.

### Tiempos de espera de conexión {#connection-timeouts}

- BlueCaster registra sus servicios en SDP (A2DP Source, AVRCP Controller / Target) para que los auriculares lo identifiquen como fuente de audio.
- Si un intento de conexión agota el tiempo de espera, la conexión a medio abrir se cierra. Puede volver a intentarlo sin reiniciar BlueCaster.
- Asegúrese de que los auriculares estén encendidos, dentro del alcance y no conectados a otro dispositivo.

#### Reintentos automáticos {#connection-retries}

- BlueCaster reintenta automáticamente una conexión fallida, hasta 3 intentos, cuando el enlace se estableció pero no transmitió nada, o cuando los auriculares no respondieron.
- Si los auriculares ya no reconocen el emparejamiento (se restablecieron o se emparejaron con otro PC), se descarta la clave guardada y se vuelve a emparejar.

El error indica entonces qué ha ocurrido:

| Mensaje | Significado |
|:--------|:------------|
| El dispositivo no respondió | Apagado, fuera de alcance o no disponible para conexión (si es nuevo: modo de emparejamiento) |
| La conexión se cortó enseguida | Condiciones de radio: vuelva a intentarlo o cambie de sitio el adaptador / el dispositivo |
| El dispositivo cerró la conexión | Ahora no acepta conexiones: se está apagando, se está cargando o está conectado a otro dispositivo |
| Error de autenticación, también tras volver a emparejar | Ponga el dispositivo en modo de emparejamiento, o elimine su entrada de la lista de emparejamientos, y vuelva a intentarlo |

#### La primera conexión {#first-connection}

La primera conexión con unos auriculares necesita el modo de emparejamiento. Las siguientes se reconectan con la clave de enlace guardada.

Si la primera conexión falla aunque los auriculares estén en modo de emparejamiento, puede que sigan conectados a un teléfono u otro PC, quizá mediante LE Audio:

1. Desconecte allí los auriculares.
2. Desactive LE Audio en la aplicación de los auriculares, si tiene esa opción.
3. Ponga los auriculares en modo de emparejamiento y vuelva a conectarlos.

El registro muestra entonces una de estas líneas:

- `signaling connection failed (0x66)`: rechazado por seguridad. Los auriculares conservan la clave de un emparejamiento anterior, por ejemplo con el Bluetooth de Windows de este PC.
- `(0x67)`: rechazado por falta de recursos. Los auriculares están ocupados con otro dispositivo.

#### Reconexión {#reconnecting}

- BlueCaster restablece automáticamente una conexión perdida, hasta 10 intentos.
- Si el PC entra en suspensión durante la transmisión, BlueCaster vuelve a conectar al reanudarse. Estos intentos no cuentan.
- Desactive **Dispositivos de audio > Reconectar automáticamente** si cambia los auriculares entre el PC y un teléfono apagándolos y encendiéndolos.
  - Así, una conexión perdida queda desconectada, y BlueCaster libera el adaptador Bluetooth para que los auriculares puedan conectarse al teléfono.
  - Vuelva a conectarlos al PC con **Conectar** en Inicio.
