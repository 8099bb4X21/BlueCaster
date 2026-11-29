---
title: Cortes y problemas de conexión
layout: default
parent: Inicio
nav_order: 2.4
---

# Cortes y problemas de conexión
{: .no_toc }

¿El sonido se corta, se entrecorta o se detiene, la conexión falla o la tasa de bits es menor de lo esperado? Esta página le ayuda a comprobar las causas habituales antes de informar.

- Resume qué resultaron ser los informes anteriores sobre estos problemas.
- Si no encaja ninguna causa, [Cómo informar](#reporting) indica qué enviar.

## Contenido
{: .no_toc .text-delta }

1. TOC
{:toc}

## Compruebe esto primero {#checklist}

La mayoría de los informes de «mala conexión» recibidos hasta ahora se debían a una de las causas siguientes. Comprobar cada una lleva un minuto.

Por qué el enlace es frágil:

- Bluetooth comparte la banda de 2.4 GHz con la Wi-Fi, los ratones y teclados inalámbricos, los receptores de auriculares inalámbricos y cualquier otra radio Bluetooth de la habitación.
- Un adaptador USB tiene una antena pequeña, y unos auriculares de botón, una aún más pequeña.
- Su cabeza está entre los auriculares y el PC.

El formulario de informe de errores tiene una casilla para cada causa. Marque las que haya probado.

{: .note }
Pruébelas de una en una y escuche unos minutos entre una y otra: si los cortes desaparecen, habrá encontrado la causa.

### 1. Apague los demás adaptadores Bluetooth de este PC {#1-turn-off-the-other-bluetooth-adapters-in-this-pc}

El Bluetooth propio de Windows (el adaptador integrado) sigue transmitiendo mientras BlueCaster transmite por el adaptador USB que tiene al lado.

- Los dos adaptadores comparten la misma banda y a menudo la misma zona de antena.
- La app de los auriculares en el PC también se conecta a través del adaptador integrado. Eso da a los auriculares un segundo enlace (consulte el punto siguiente).

**Qué hacer**: deshabilite el adaptador integrado en el Administrador de dispositivos mientras usa BlueCaster, o al menos durante la prueba. BlueCaster muestra un aviso en Inicio cuando detecta otro adaptador activo.

**Según los informes**: un probador veterano señaló un segundo adaptador activo como una de las dos causas de las conexiones inestables y los cambios de códec.

### 2. Deje a los auriculares una sola conexión {#2-give-the-headphones-one-connection-only}

La conexión doble (multipunto) permite a los auriculares estar conectados a la vez a un teléfono y al PC. Cada conexión consume tiempo de radio. Mientras el multipunto está activado, algunos auriculares además:

- ofrecen menos códecs
- rechazan el enlace manos libres (y no se ve el nivel de batería)
- reservan un extremo de códec para el otro dispositivo

La app complementaria de los auriculares también cuenta. La app mantiene abierto su propio enlace, en el teléfono o en el Bluetooth de este PC, aunque solo la use para la batería o el ecualizador.

**Qué hacer**, para la prueba:

1. Desactive la conexión doble en la app de los auriculares.
2. Apague el Bluetooth del teléfono.
3. Cierre la app complementaria en el teléfono y en el PC.
4. Vuelva a conectar desde BlueCaster.

**Según los informes**:

- La conexión doble es la otra causa que señaló ese probador. Los cambios de códec fueron mucho más fluidos al desconectar la app complementaria.
- Unos auriculares rechazaron una primera conexión mientras seguían conectados a un teléfono con LE Audio activado.
- Varios auriculares de botón ofrecieron a BlueCaster menos códecs o una tasa de bits menor mientras intervenía un teléfono o su app.
- Los auriculares Sony desactivan LDAC mientras el multipunto está activado.

### 3. Cambie de sitio el adaptador {#3-move-the-adapter}

- Use un **puerto USB 2.0**, o un cable alargador USB corto. Los puertos y cables USB 3 radian ruido en la banda de 2.4 GHz, justo donde está el adaptador.
- Mantenga el adaptador **lejos de otros receptores inalámbricos**: receptores de ratón y teclado gaming, receptores de auriculares inalámbricos, antenas Wi-Fi. Un receptor en el puerto contiguo es una causa frecuente de exactamente este patrón.
- Mantenga el adaptador **a la vista de los auriculares**. Un PC bajo la mesa, con usted y la mesa en medio, pierde mucha señal. Un cable alargador USB que suba el adaptador a la mesa ayuda más que cualquier otra cosa.

**Según los informes**:

- Un receptor de ratón gaming junto al adaptador, en un PC sin adaptador Wi-Fi que guiara el AFH, limitó el enlace a unos 750 kbps. El adaptador marcó como malos hasta 46 de los 79 canales.
- Unos auriculares de botón a un metro del adaptador seguían teniendo una señal débil. Eso bastó para un corte total cada pocos minutos cerca del límite de la tasa de bits.

### 4. Mantenga la Wi-Fi de 2.4 GHz lejos del enlace {#4-keep-24-ghz-wi-fi-away-from-the-link}

Conecte este PC a una Wi-Fi de 5 o 6 GHz. Si puede, haga lo mismo con el teléfono y los demás dispositivos cercanos al PC.

Si la de 2.4 GHz tiene que seguir activa, BlueCaster indica al adaptador que evite el canal que usa la Wi-Fi de este PC (AFH, Automático). BlueCaster no puede ver ese canal en estos casos:

- el PC no tiene adaptador Wi-Fi
- el PC está conectado por cable
- el PC usa otra banda distinta de la red de 2.4 GHz del router

En esos casos:

1. Averigüe el canal del router: en su página de administración o con una app de análisis Wi-Fi en el teléfono.
2. Si el canal va cambiando, fíjelo en un solo canal en el router.
3. Escriba el canal en **Adaptador > Evitar canales Wi-Fi > Manual**, por ejemplo `6` u `11`.

Consulte [Calidad del enlace y AFH](usage#link-quality).

**Según los informes**: LDAC 990 kbps perdió unos 1.700 paquetes en 5 minutos en una red de 2.4 GHz muy cargada. LDAC solo perdió 33 en 15 minutos después de fijar el router en un canal y poner AFH en Manual con ese canal.

### 5. Deje margen al enlace {#5-give-the-link-headroom}

En el mejor de los casos, un enlace Bluetooth transporta poco más de 1 Mbps.

- LDAC 990 kbps, LHDC V5 a 900 y 1000 kbps y SBC XQ con un bitpool alto apenas dejan sitio para las retransmisiones.
- Los auriculares true wireless reenvían el audio de un auricular al otro, lo que también consume tiempo de radio. Por eso, 900 kbps o más les cuesta incluso con un enlace limpio.

**Qué hacer**:

- Pruebe **ABR** (tasa de bits adaptativa; LDAC, LHDC V5, aptX Adaptive, bitpool adaptativo para SBC), o un nivel menos: LDAC 660, LHDC V5 500, SBC XQ bitpool de 29 a 36.
- Compruebe si los cortes persisten con **SBC o AAC**. Si es así, la causa no es la tasa de bits.
- Compruebe los auriculares: emparéjelos con un teléfono, elija allí el mismo códec y la misma tasa de bits y escuche en el mismo sitio. Si también se cortan, el límite está en los auriculares.

**Según los informes**:

- En un enlace que transportaba 750 kbps, todo lo que pasaba de 500 kbps se cortaba, mientras que ABR no tuvo ningún corte.
- SBC XQ por encima del bitpool 36 se quedó en silencio en unos auriculares de botón económicos cuya capacidad SBC permitía 53.
- En esos mismos auriculares, LHDC V5 se cortaba de forma aleatoria, mientras que LDAC era estable.
- Un enlace limpio sí puede con una tasa de bits alta: el adaptador integrado de un portátil transmitió LDAC 990 kbps durante 5 minutos sin perder ningún paquete.

### 6. Actualice BlueCaster {#6-update-bluecaster}

Varios tirones que parecían problemas de radio eran errores de la aplicación. Todos están corregidos en la versión actual ([Actualizaciones](usage#updates)):

- La 2.0.1 enviaba el audio más rápido que en tiempo real cuando un cable virtual lo entregaba tarde. Se oían segundos de sonido y de silencio alternos.
- Tras Desconectar > Conectar, la transmisión se entrecortaba hasta reiniciar la aplicación.
- Una pila Bluetooth obsoleta se negaba a conectar tras la suspensión, una sesión larga o muchos reinicios.

Si el problema desaparece tras actualizar, no hace falta ningún informe.

## Cómo leer Calidad del enlace {#link-quality}

**Diagnóstico > Calidad del enlace** (y el gráfico de Inicio) muestra si el problema está en la radio, en el PC o en la aplicación. Haga una captura de pantalla mientras ocurre el problema y adjúntela al informe.

| Qué ve | Qué significa | Apunta a |
|:--|:--|:--|
| **Señal respecto al ideal** muy por debajo de 0 (unos -25 dB o menos) | La señal de los auriculares llega al adaptador muy por debajo del rango ideal del adaptador. No es un nivel absoluto: 0 es el ideal y -30 son 30 dB por debajo, así que con -30 aún se puede reproducir, pero sin margen | Radio: distancia, su cabeza y su cuerpo, colocación del adaptador |
| **Cola de envío** llena, **paquetes descartados antes del envío** en aumento, tasa de bits por debajo de la del códec | Los paquetes esperaron demasiado a la radio; el enlace no puede transportar esta tasa de bits ahora mismo | Radio o interferencias, o una tasa de bits demasiado alta |
| **Salto de frecuencia (AFH)** dando saltos, o fijo en 79 mientras se pierden paquetes | El adaptador marca como malos los canales en los que ve errores; en 79 ha dejado de distinguirlos | Interferencias: Wi-Fi, otros receptores, un segundo adaptador Bluetooth |
| **Audio descartado en la captura** en aumento, Inicio indica **PC ocupado** | El PC no entregó el audio a tiempo | El PC: la carga, el dispositivo de captura, un cable virtual |
| Todo plano y vacío, pero silencio o tirones | El enlace está bien y en el PC no se descarta nada | La aplicación o el decodificador de los auriculares: infórmelo con el paquete de diagnóstico |

{: .note }
El PC no puede ver el lado receptor. Para medir lo que llega de verdad, la [prueba con receptor par](usage#receiver) usa un PC con Linux en lugar de los auriculares.

## Lo que deciden los auriculares {#headphones}

Algunos informes de «solo me da 400 kbps» o «falta LDAC» no tienen nada que ver con el enlace. Los auriculares indican a BlueCaster qué códecs y tasas de bits aceptan, y BlueCaster lo respeta, igual que Android. La línea de registro `remote supports ...` muestra lo que ofrecieron.

- Los **Huawei FreeBuds** ofrecen LDAC a un PC solo después de que su app AI Life haya activado «priorizar la calidad de sonido» con la multiconexión desactivada. Si no, solo ofrecen SBC y AAC. Desde la 2.0.2, BlueCaster pide ese modo automáticamente cuando se elige LDAC con la selección automática desactivada.
- Los **auriculares LHDC V5** anuncian una tasa de bits máxima.
  - Un modelo anunciaba 400 kbps en el modo de 96 kHz de su app y 1000 kbps en el de 192 kHz.
  - Los OPPO Enco Free4 y Enco X4 anuncian 400 kbps y 48 kHz a un PC, independientemente del ajuste de la app.
  - La 2.0.2 pide Hi-Res a los auriculares OPPO mediante su propio protocolo cuando LHDC V5 transmite con ABR desactivado, y se reconecta una vez para aplicarlo. Aún no se ha confirmado con auriculares reales.
- **ABR** mantiene LHDC V5 en 400 kbps o menos, como en Android.
- Un códec que los auriculares **reservan para otro dispositivo** no aparece mientras ese dispositivo está conectado ([Falta un códec mientras los auriculares están conectados a otro dispositivo](usage#sep-in-use)).

Para ver qué ofrecen: [Comprobar qué ofrecen sus auriculares](usage#codec-fallback).

## La conexión falla {#connecting}

El error de Inicio indica qué ha pasado; la tabla de [Tiempos de espera de conexión](usage#connection-timeouts) explica cada mensaje. Los casos de radio:

| Mensaje | Causa | Qué hacer |
|:--|:--|:--|
| **El dispositivo no respondió** (Page Timeout) | El dispositivo está apagado, fuera de alcance o no está en modo de emparejamiento para una primera conexión. O el adaptador sigue con su firmware de ROM | Encienda el dispositivo, acérquelo o póngalo en modo de emparejamiento. La pantalla Adaptador muestra si el firmware del adaptador está cargado |
| **La conexión se cortó enseguida** | Condiciones de radio, o los auriculares están ocupados con otro dispositivo | Vuelva a intentarlo o cambie de sitio el adaptador |
| **Error de autenticación**, o el registro dice `signaling connection failed (0x66)` | Los auriculares conservan la clave de un emparejamiento anterior, normalmente con el Bluetooth de Windows de este mismo PC | Consulte los pasos siguientes |
| El registro dice `(0x67)` | Los auriculares están ocupados con otro dispositivo, por ejemplo un teléfono con LE Audio activado | Consulte los pasos siguientes |

Si el error es de clave o de dispositivo ocupado:

1. Desconecte los demás dispositivos.
2. Desactive LE Audio en la app de los auriculares.
3. Ponga los auriculares en modo de emparejamiento y conecte una vez. Las conexiones siguientes usan la clave guardada.

Otros casos de conexión:

- **Adaptador Realtek sin su firmware**: el adaptador no encuentra nada al buscar y agota el tiempo de espera en cada conexión, o se abre bien y luego nunca transmite. En un caso, el archivo de firmware resultó ser una página web guardada.
- Los auriculares **no pueden conectarse al teléfono** tras Desconectar: desde la 2.0.2, Desconectar libera el enlace. Si cambia los auriculares del PC al teléfono apagándolos y encendiéndolos, desactive **Reconectar automáticamente**.

## Qué resultaron ser los informes {#reports}

Todos los informes sobre el lado inalámbrico recibidos hasta ahora, agrupados según su causa final.

| Causa | Informes | Ejemplos |
|:--|:--|:--|
| **Entorno**: la radio, la colocación, otro dispositivo | Alrededor de un tercio | Wi-Fi de 2.4 GHz en los mismos canales, un receptor de ratón gaming junto al adaptador, un segundo adaptador Bluetooth activo, conexión doble y una app complementaria en ejecución, una tasa de bits sin margen en auriculares true wireless, una señal débil de unos auriculares de botón pequeños, un archivo de firmware que era una página web guardada |
| **Auriculares**: lo que ofrecen a un PC | Alrededor de un cuarto | LDAC solo tras el modo de calidad de sonido de Huawei, LHDC V5 limitado a 400 kbps por el modo propio de los auriculares, Hi-Res configurado por el protocolo de OPPO, un códec reservado para el teléfono |
| **Aplicación**: un error de BlueCaster, todos corregidos | Menos de la mitad | Audio enviado más rápido que en tiempo real con un cable virtual, tirones tras Desconectar > Conectar, una pila Bluetooth obsoleta tras la suspensión o muchos reinicios, el enlace mantenido tras Desconectar, auriculares que inician la conexión tomados por una clave incorrecta, una caché de códecs que ocultaba LDAC, adaptadores no reconocidos (un chip, una clase USB, una vinculación de controlador que aún no estaba activa) |

Lo que destaca:

- **Los tirones y los cortes se reparten casi a partes iguales** entre la aplicación (errores de temporización en 2.0.1 y las primeras betas de 2.0.2) y el entorno.
  - Los dos casos de interferencias medidos muestran lo mismo: la tasa de bits enviada cae a entre 550 y 800 kbps, la cola de envío se llena y el mapa de canales del adaptador llega a 79 de 79.
- **Los problemas de conexión fueron sobre todo la aplicación**, y casi todos en el mismo caso: los auriculares abren ellos mismos la conexión al encenderse.
  - El emulador de Bluetooth no puede reproducir ese caso, así que estas correcciones se basan en los registros de los usuarios.
- **«Falta un códec» y «tasa de bits bloqueada» eran los auriculares**, que deciden qué ofrecer a un PC, normalmente según su app complementaria.
- Algunos problemas **parecían de radio pero no lo eran**:
  - silencio con AAC en un modelo (el formato de trama)
  - la salida de Windows que se quedó en el cable virtual después de apagar los auriculares
  - unos segundos de sonido por los altavoces mientras un cambio de códec se reconecta
  - sonido también en unos auriculares con cable (así funciona el Loopback del sistema)

## Cómo informar {#reporting}

Si las comprobaciones anteriores no han dado con la causa, abra un [informe de error](https://github.com/SeiyaFunaokaJP/BlueCaster/issues/new?template=bug_report.yml) y marque lo que haya probado. Esto ayuda a resolver rápido un informe sobre el lado inalámbrico:

1. En **Diagnóstico > Informar de un problema**, ponga **Registro detallado** en **Detallado (debug)** y reproduzca el problema.
2. El **paquete de diagnóstico**: **Paquete de diagnóstico > Guardar…** con **Incluir capturas HCI** activado y, después, **Informar en GitHub**.
   - El paquete contiene las líneas de estado de la transmisión (cola de envío, paquetes descartados, señal, canales AFH a lo largo del tiempo).
   - El paquete contiene también la captura HCI de una conexión fallida, que muestra dónde se detuvieron los paquetes.
3. Una **captura de pantalla de Calidad del enlace** mientras ocurre el problema.
4. Si también ocurre con **SBC o AAC**, y con una **tasa de bits menor**.
5. Sus respuestas a las preguntas del formulario sobre Conexión doble, Otro adaptador Bluetooth y Wi-Fi.
