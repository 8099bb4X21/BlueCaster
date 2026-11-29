---
title: Instalación
layout: default
parent: Inicio
nav_order: 1
---

# Instalación
{: .no_toc }

## Contenido
{: .no_toc .text-delta }

1. TOC
{:toc}

---

## Requisitos previos {#prerequisites}

- **Windows 10 / 11** (x64 o ARM64)
- **Un adaptador Bluetooth USB para BlueCaster**:
  - Se recomienda un adaptador aparte.
  - Un adaptador USB integrado también sirve, pero entonces Windows se queda sin Bluetooth propio (consulte el [Paso 2](#winusb)).

Ya no necesita [Zadig](https://zadig.akeo.ie/): BlueCaster asigna el controlador WinUSB al adaptador por usted. Zadig sigue funcionando (consulte [Usar Zadig en su lugar](#zadig)).

## Instalar BlueCaster {#installing-bluecaster}

Cada [versión](https://github.com/SeiyaFunaokaJP/BlueCaster/releases) se publica en dos formatos con los mismos archivos.

| | Instalador | Portable |
|:--|:--|:--|
| Archivo (x64) | `BlueCaster-<version>-win64-setup.exe` | `BlueCaster-<version>-win64-portable.zip` |
| Archivo (ARM64) | `BlueCaster-<version>-arm64-setup.exe` | `BlueCaster-<version>-arm64-portable.zip` |
| Cómo se inicia | Entrada **BlueCaster** del menú Inicio | Extráigalo en cualquier carpeta y ejecute `bluecaster.exe` |
| Actualizaciones | Se instalan desde la aplicación (**Configuración > Actualizaciones > Actualizar ahora**) | La aplicación solo avisa |
| Ubicación de los programas | `%LOCALAPPDATA%\BlueCaster\` | Donde lo extraiga |

- **Instalador**: instala para el usuario actual sin derechos de administrador, y añade una entrada en el menú Inicio y un desinstalador. La carpeta de programas contiene los tres programas, el desinstalador y una carpeta `licenses\` con los textos de licencia.
- **Portable**: mantenga juntos los tres programas (`bluecaster.exe`, `bluecaster-core.exe`, `bluecaster-driver.exe`).
- **Configuración**: ambos formatos guardan la configuración, los perfiles, las claves de enlace y el firmware en `%APPDATA%\BlueCaster`, así que puede cambiar de uno a otro.

{: .warning }
La desinstalación elimina `%APPDATA%\BlueCaster`, salvo que desactive **Eliminar los datos de usuario**. Una desinstalación silenciosa conserva la carpeta.

### Actualizar desde la v1 {#from-v1}

Ejecute el instalador sobre la v1. Los perfiles, los emparejamientos con los auriculares y los archivos de firmware se mantienen, así que no hace falta volver a emparejar los auriculares.

- La página **Listo para Instalar** del instalador indica qué versiones anteriores desinstalará primero (la v1, o cualquier 2.0.x).
- Si la v1 está en ejecución, el instalador le pide que la cierre.
- El instalador desinstala la v1, pero conserva la carpeta de configuración.
- Un adaptador que ya tiene WinUSB (instalado con Zadig) lo conserva.
- Si **Iniciar con Windows** estaba activado, Windows inicia ahora la v2.
- En su primer inicio, la v2 copia la configuración de la v1 en `%APPDATA%\BlueCaster\backup\v1\` antes de leerla.

### Actualizar desde la 2.0.x (A2DP Windows Bridge) {#from-2x}

BlueCaster 3.0.0 es el nuevo nombre de A2DP Windows Bridge. Ejecute el instalador de la 3.0.0 sobre la 2.0.x instalada: el instalador quita automáticamente la versión anterior y conserva la configuración.

- La entrada del menú Inicio y la de **Iniciar con Windows** pasan a llamarse «BlueCaster».
- En el primer inicio, la 3.0.0 cambia el nombre de la carpeta `%APPDATA%\A2DPWB` a `%APPDATA%\BlueCaster` y ordena los archivos en subcarpetas (consulte [Configuración y archivos](architecture#settings-and-files)).
- `backup\v2\` guarda una copia de la configuración y los emparejamientos de la 2.0.x. Para volver a la 2.0.2, copie esos archivos de nuevo en `%APPDATA%\A2DPWB`.
- Los auriculares pueden seguir mostrando el antiguo nombre Bluetooth «A2DPWB» hasta que los vuelva a emparejar.

## Paso 1: Configuración inicial {#first-run}

El **Asistente de configuración** le lleva de un adaptador nuevo a una primera conexión en cuatro pasos. Conecte el adaptador Bluetooth USB e inicie BlueCaster.

- El asistente se abre en el primer inicio: cuando aún no hay ningún dispositivo de audio o ningún adaptador con WinUSB.
- Una vez que termina u omite el asistente, ya no vuelve a abrirse automáticamente. Añada los dispositivos en **Inicio** o en **Dispositivos de audio**.
- **Configurar más tarde** omite el resto. **Configuración > Ejecutar la configuración inicial** vuelve a abrir el asistente.

### 1. Elegir el adaptador {#1-choose-the-adapter}

- El paso muestra los adaptadores Bluetooth USB encontrados. Si falta el suyo, conéctelo y pulse **Actualizar**.
- Una etiqueta verde **Compatible** o roja **No compatible** indica si BlueCaster puede usar cada adaptador.
- Los adaptadores no compatibles aparecen en la lista, pero no se pueden elegir.

### 2. Controlador y firmware {#2-driver-and-firmware}

El paso indica lo que va a hacer. Después, **Preparar este adaptador** hace lo siguiente:

- BlueCaster reemplaza el controlador del adaptador por WinUSB. Windows solicita permiso de administrador (consulte el [Paso 2](#winusb)).
- BlueCaster descarga los archivos de firmware de Realtek que necesite el adaptador (consulte [Firmware](#firmware)).

Copie a mano en la carpeta de firmware el firmware que BlueCaster no pueda descargar.

{: .warning }
Si Windows tiene dispositivos emparejados a través de este adaptador (por ejemplo, un teclado o un ratón en un adaptador integrado), **Preparar este adaptador** los muestra primero. Esos dispositivos dejan de funcionar en Windows mientras BlueCaster usa el adaptador. **Cancelar** los mantiene en funcionamiento.

- Los dispositivos con su propio receptor USB no se ven afectados.
- Para que los demás dispositivos sigan funcionando, use BlueCaster con un adaptador USB aparte.
- **Reemplazar por el controlador WinUSB**, en la pantalla **Adaptador**, también muestra estos dispositivos.

### 3. Encontrar los dispositivos de audio {#3-find-your-audio-devices}

La búsqueda empieza automáticamente.

1. Ponga el dispositivo de audio en modo de emparejamiento.
2. Pulse **Conectar** junto a él, o escriba su dirección y pulse **Usar**.
3. BlueCaster guarda el dispositivo con el mejor códec que admite (Automático) y se conecta.
4. El dispositivo aparece en **Dispositivos emparejados** con un punto de estado, y la búsqueda se detiene.

- **Añadir un dispositivo** desconecta el dispositivo y reanuda la búsqueda de otro. El primer dispositivo sigue guardado. Puede olvidar uno equivocado en **Dispositivos emparejados**.
- **Importar emparejamientos de Windows** aparece cuando Windows ha emparejado dispositivos a través de este adaptador. Su botón **Importar** los muestra, todos marcados (consulte el [Paso 3](#headphones)).
- **Siguiente** funciona también sin dispositivo. Puede añadir dispositivos de audio más tarde en **Dispositivos de audio**.
- Puede cambiar el códec más tarde en **Códecs**.

#### Cables virtuales {#virtual-cables}

Los dispositivos nuevos capturan el **Hi-Fi Cable** si está instalado y, si no, VB-CABLE.

| Cable | Recomendado para | En la configuración inicial |
|:--|:--|:--|
| Hi-Fi Cable | El sonido (añade el menor retardo) | **Descargar** abre la página de VB-Audio |
| VB-CABLE | El micrófono de los auriculares | **Instalar** descarga el paquete de VB-CABLE de VB-Audio (1,3 MB) y lo instala |

- Si falta un cable, el paso muestra un aviso. Su **Más información** muestra ambos cables.
- Al instalar VB-CABLE aparece una solicitud de permisos de administrador. Si la solicitud no aparece, reinicie Windows.
- Un cable instalado muestra **Desinstalar** en su lugar.
- Cuando BlueCaster encuentra un cable por primera vez más adelante:
  - Los dispositivos con **Dispositivo predeterminado** pasan a capturar ese cable (VB-CABLE solo mientras el Hi-Fi Cable no esté instalado).
  - Los dispositivos cuyo micrófono no tiene una salida que funcione envían el micrófono a ese cable.

{: .note }
Ambos cables son donationware de VB-Audio ([vb-cable.com](https://vb-cable.com/)), como indica **Acerca de**. BlueCaster no incluye VB-CABLE, y las donaciones van a VB-Audio. VB-Audio pide a empresas y otras organizaciones una licencia por instalación ([licencias](https://vb-audio.com/Services/licensing.htm)).

### 4. Configuración general {#4-general-settings}

- El tema, **Inicio**, **Notificaciones** y la comprobación de actualizaciones: los mismos controles que en Configuración.
- Los cambios se guardan al instante.
- La primera configuración activa **Iniciar con Windows** e **Iniciar en la bandeja**.

## Paso 2: Asignar WinUSB al adaptador {#winusb}

BlueCaster se comunica directamente con el adaptador Bluetooth USB mediante WinUSB, el controlador USB genérico incluido en Windows. Se recomienda un **adaptador dedicado**: así el Bluetooth integrado sigue funcionando con normalidad en Windows.

El paso **Controlador y firmware** de la configuración inicial hace los pasos 2 a 4 con **Preparar este adaptador**. Para hacerlos a mano:

1. Abra la pantalla **Adaptador**.
2. El **Controlador** del adaptador indica **Controlador original** (o **Sin controlador**): el controlador que instaló Windows o el fabricante, que WinUSB reemplaza. Haga clic en **Reemplazar por el controlador WinUSB**.
3. Lea la confirmación y continúe. Windows solicita permiso de administrador (UAC).
4. El controlador indica ahora **Controlador WinUSB**.

Si Windows no puede cargar WinUSB en ese momento (porque el adaptador está en uso), BlueCaster se lo indica, y la línea del controlador muestra **Reconecte o reinicie Windows**.

- Desconecte el adaptador y vuelva a conectarlo. Si es un adaptador integrado, reinicie Windows.
- Hasta entonces, la conexión falla con `failed to initialize WinUSB (error 50)` en el registro.

{: .warning }
Mientras WinUSB esté asignado, el Bluetooth de Windows ya no ve el adaptador. Los dispositivos emparejados con Windows a través de ese adaptador dejan de funcionar hasta que se restaure el controlador. Use el Bluetooth integrado para los periféricos habituales (teclado, ratón, etc.).

{: .warning }
También puede ceder a BlueCaster un adaptador integrado que sea un dispositivo USB (uno de Realtek en muchos portátiles). Pero entonces **el PC se queda sin Bluetooth de Windows** (configuración de Bluetooth, ratones, teclados, otros dispositivos de audio) hasta que restaure su controlador.

### Devolver el adaptador a Windows {#giving-the-adapter-back-to-windows}

**Restaurar el controlador original**, en la pantalla **Adaptador**, devuelve el adaptador a Windows.

- Windows vuelve a elegir su propio controlador (normalmente su controlador Bluetooth), y el adaptador funciona con el Bluetooth de Windows.
- BlueCaster no puede transmitir a través del adaptador hasta que vuelva a asignar WinUSB.
- Windows usa un solo adaptador Bluetooth a la vez. Si hay otro adaptador activo, BlueCaster se lo indica tras la restauración. Para usar este adaptador en Windows, deshabilite el otro en el Administrador de dispositivos y vuelva a conectar este.

Los auriculares que BlueCaster volvió a emparejar tienen una clave nueva. Para los auriculares que Windows tenía emparejados a través de este adaptador, la restauración pasa la clave nueva a Windows, así que se conectan allí sin volver a emparejarlos.

{: .note }
**Limitación:** solo se transfieren los emparejamientos clásicos, no las claves LE. Un dispositivo que Windows usa por LE (LE Audio) debe volver a emparejarse en Windows. El modo de desarrollador puede intentar transferir las claves LE: **Desarrollador > Depuración**.

### Al desinstalar {#when-you-uninstall}

Una página del asistente de desinstalación ofrece estas opciones:

| Opción | Qué hace | Predeterminado |
|:--|:--|:--|
| **Restaurar el controlador Bluetooth original** | Lo mismo que **Restaurar el controlador original**, para cada adaptador al que BlueCaster asignó WinUSB. Una sola solicitud de permisos de administrador | Activada |
| **Eliminar los datos de usuario** | Elimina la configuración, los códecs, los emparejamientos y el firmware de `%APPDATA%\BlueCaster`, y lo que recuerda la ventana, como **Mostrar solo los códecs compatibles** | Activada |
| **Quitar VB-CABLE** | Quita VB-CABLE. Solo aparece cuando VB-CABLE está instalado | Desactivada, porque otras aplicaciones pueden usarlo |
| **Quitar Hi-Fi Cable** | Quita el Hi-Fi Cable. Solo aparece cuando el cable está instalado | Desactivada, porque otras aplicaciones pueden usarlo |

- Si los únicos adaptadores con WinUSB se configuraron con Zadig o con la v1, BlueCaster no tiene registro de ellos. **Restaurar el controlador Bluetooth original** aparece entonces desactivada. Si la activa, Windows elige el controlador de esos adaptadores.
- Las actualizaciones mantienen WinUSB, igual que una desinstalación silenciosa (`/S`).
- Los cables se quitan sin la ventana del instalador de VB-Audio, tras una solicitud de permisos de administrador de Windows.
- Después, Windows busca cambios de hardware para que el cable desaparezca de la lista de Sonido. Solo se ofrece reiniciar si el cable sigue en la lista.

### Usar Zadig en su lugar {#zadig}

Un controlador WinUSB instalado con [Zadig](https://zadig.akeo.ie/) funciona igual de bien:

1. Abra Zadig y vaya a **Options > List All Devices**.
2. Seleccione su adaptador Bluetooth USB en la lista desplegable.
3. Seleccione **WinUSB** como controlador de destino y haga clic en **Replace Driver**.

### A mano en el Administrador de dispositivos {#device-manager}

Puede hacer lo mismo a mano en el Administrador de dispositivos de Windows (clic derecho en **Inicio** > **Administrador de dispositivos**) cuando:

- el adaptador no aparece en la lista de BlueCaster,
- falla un botón de la pantalla **Adaptador**, o
- su adaptador se comporta de forma distinta a otros de su tipo.

Ambas tareas requieren permisos de administrador. Los nombres de los menús pueden variar un poco según la versión de Windows.

**Reemplazar por el controlador WinUSB**

1. Busque el adaptador. Normalmente está en **Bluetooth** con su propio nombre (por ejemplo «TP-Link Bluetooth USB Adapter»), o aparece con una marca amarilla cuando su controlador no pudo iniciarse.
   - **Ver > Dispositivos por conexión** ayuda a distinguirlo del Bluetooth integrado del equipo.
   - No toque el Bluetooth integrado, salvo que quiera cederlo a BlueCaster.
2. Haga clic derecho en el adaptador > **Actualizar controlador** > **Buscar controladores en mi equipo** > **Elegir en una lista de controladores disponibles en el equipo**.
3. Si Windows pide un tipo de dispositivo, elija **Dispositivos de bus serie universal**.
4. Desmarque **Mostrar hardware compatible**. Elija el fabricante **Dispositivo WinUsb** y el modelo **Dispositivo WinUsb**, haga clic en **Siguiente** y confirme la advertencia.
5. El adaptador aparece ahora como **Dispositivo WinUsb** en **Dispositivos de bus serie universal**. Reinicie BlueCaster (o vuelva a abrir la pantalla **Adaptador**). BlueCaster usa el adaptador igual que después de Zadig.

**Restaurar el controlador original**

1. En **Dispositivos de bus serie universal**, haga clic derecho en el adaptador (**Dispositivo WinUsb**) > **Desinstalar el dispositivo**.
   - Si el controlador WinUSB vino de Zadig, marque también **Intentar quitar el controlador de este dispositivo**. Si no, Windows vuelve a elegir el controlador de Zadig.
2. Desconecte el adaptador y vuelva a conectarlo (o **Acción > Buscar cambios de hardware**). Windows instala su propio controlador y el adaptador aparece en **Bluetooth**.
3. Si en cambio el adaptador aparece ahí con una marca amarilla (su controlador no pudo iniciarse, por ejemplo con el código 31), el controlador del fabricante no funciona con él. Tiene dos opciones:
   - clic derecho > **Actualizar controlador** > **Buscar controladores en mi equipo** > **Elegir en una lista de controladores disponibles en el equipo** > **Adaptador Bluetooth genérico**, o
   - asignar de nuevo WinUSB como arriba para usar el adaptador con BlueCaster.

## Paso 3: Encontrar los auriculares {#headphones}

**Buscar dispositivos** (en **Dispositivos de audio**) busca auriculares cercanos con el adaptador USB. Ponga antes los auriculares en modo de emparejamiento.

- La búsqueda dura 30 segundos y muestra los dispositivos a medida que responden.
- En la configuración inicial, la búsqueda empieza automáticamente y continúa hasta que:
  - se conecta un dispositivo (**Añadir un dispositivo** lo desconecta y reanuda la búsqueda),
  - pulsa **Detener búsqueda**, o
  - cierra la configuración inicial.
- Los dispositivos con los que BlueCaster ya se ha emparejado aparecen como **Emparejado**.

### Escribir la dirección a mano {#entering-the-address-by-hand}

Si la búsqueda no encuentra los auriculares, escriba su dirección Bluetooth en **Manual:** y haga clic en **Usar**.

BlueCaster da formato a las direcciones escritas o pegadas sobre la marcha. `AA:BB:CC:DD:EE:FF`, `aa-bb-cc-dd-ee-ff`, `AABBCCDDEEFF` y `AA BB CC DD EE FF` se convierten todas en `AA:BB:CC:DD:EE:FF`.

**Desde la Configuración de Windows** (si los auriculares se emparejaron con el Bluetooth integrado del PC):
1. Abra **Configuración > Bluetooth y dispositivos**.
2. Haga clic en su dispositivo de audio.
3. Haga clic en **Propiedades**.
4. Se muestra la dirección Bluetooth (formato: `AA:BB:CC:DD:EE:FF`).

**Desde la línea de comandos** (cierre antes BlueCaster, bandeja > **Salir**):
```
bluecaster-core.exe --cli --scan
```

### Importar emparejamientos de Windows {#importing-pairings-from-windows}

Los auriculares que Windows emparejó a través de este adaptador antes de que tuviera WinUSB pueden conservar ese emparejamiento.

- **Importar emparejamientos de Windows** aparece en el paso de dispositivos de la configuración inicial cuando hay dispositivos así.
- El botón los muestra, todos marcados, e importa los marcados. Después se conectan sin modo de emparejamiento.
- Windows solicita permiso de administrador.
- Un dispositivo así no suele estar en modo de emparejamiento, por lo que no aparece en la búsqueda.
- Si el dispositivo aparece, o si escribe su dirección, **Conectar** o **Añadir** avisa primero de que Windows lo emparejó. **Añadir de todos modos** lo empareja de nuevo como un dispositivo nuevo.

### Valores predeterminados {#defaults}

Los auriculares empiezan con estos valores predeterminados, que dan el mejor sonido:

- Códec: **Automático** (**Códecs**)
- Origen de salida: el audio del sistema (**Dispositivos de audio**)

Consulte [Uso](usage) para todo lo demás.

---

## Firmware (adaptadores Realtek) {#firmware}

Los adaptadores Bluetooth USB basados en Realtek (p. ej., TP-Link UB500 o adaptadores RTL8761BU) necesitan firmware propietario para funcionar.

- Los adaptadores CSR no necesitan firmware.
- Los adaptadores Intel, MediaTek MT79xx, Qualcomm y Broadcom pueden necesitar sus propios archivos de firmware: consulte [Adaptadores recomendados](#adapters).
- BlueCaster detecta el chipset del adaptador y muestra qué archivos de firmware se necesitan.

{: .note }
Sin el firmware, un adaptador Realtek se abre igualmente y responde con su código de ROM, así que parece estar bien. Pero la conexión o la transmisión fallan, y BlueCaster indica que el firmware no está cargado. Un adaptador conserva el firmware cargado en una sesión anterior hasta que pierde la alimentación. Por eso, aunque se quiten los archivos, el adaptador puede seguir funcionando hasta que se reinicie el PC o se desconecte el adaptador.

### En la aplicación (descarga guiada) {#in-the-app-guided-download}

La pantalla **Adaptador** (y el paso **Controlador y firmware** de la configuración inicial) muestra el estado del firmware del adaptador:

| Estado | Significado |
|:--|:--|
| **Firmware correcto** | Los archivos de firmware están en su sitio |
| **No necesita archivos de Realtek** | Un adaptador que BlueCaster no reconoce, con el chip en **No Realtek** |
| **Firmware no encontrado** | Faltan archivos. El estado indica los nombres de los archivos necesarios |

Para añadir los archivos que faltan:

1. Pulse **Abrir página de descarga** para abrir la página [linux-firmware/rtl_bt](https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/tree/rtl_bt) en el navegador.
2. Descargue los archivos `.bin` necesarios.
3. Pulse **Abrir carpeta de firmware** y coloque allí los archivos.

#### Descarga automática {#automatic-download}

Para los chips de la lista **Chip Bluetooth**, **Descargar firmware** lo hace por usted. Tras confirmar, BlueCaster:

1. descarga los archivos de linux-firmware (kernel.org),
2. comprueba cada uno con el SHA-256 esperado y
3. lo guarda en la carpeta de firmware.

- Si linux-firmware no tiene archivo config para un chip, BlueCaster guarda un `_config.bin` vacío, y el chip usa su propia configuración.
- Los archivos no forman parte de BlueCaster. Solo se descargan cuando usted lo pide.

#### RTL8761B con el controlador de Windows de Realtek {#rtl8761b-with-realteks-windows-driver}

Un adaptador RTL8761B (como el TP-Link UB500) no necesita ninguna descarga si el controlador de Windows de Realtek está instalado en el PC.

- BlueCaster usa entonces el firmware de ese controlador. El controlador sigue instalado después de pasar el adaptador a WinUSB.
- Para cargar otro firmware, como el de Linux, seleccione **Usar firmware personalizado** en el recuadro de firmware del adaptador, en la pantalla **Adaptador**. BlueCaster carga entonces los archivos de la carpeta de firmware.
- Para volver atrás, seleccione **Usar el firmware del controlador**.

#### Otros fabricantes {#other-vendors}

Los adaptadores de otros fabricantes no tienen la opción **Chip Bluetooth**. En su lugar, una etiqueta indica de dónde viene el firmware:

| Etiqueta | Fabricante | Notas |
|:--|:--|:--|
| **Del controlador de MediaTek** | MediaTek | Se lee del controlador de Windows del fabricante, que sigue instalado tras WinUSB |
| **Del controlador de Qualcomm** | Qualcomm | Se lee del controlador de Windows del fabricante, que sigue instalado tras WinUSB |
| **Del controlador Wi-Fi** | Marvell | Mantenga el Wi-Fi activado |
| **De la carpeta de firmware** | Intel | Con **Abrir página de descarga**, **Abrir carpeta de firmware** y **Guía de configuración** |
| **Opcional** | Broadcom | El `.hcd` de Broadcom |
| **No necesario** | CSR, Barrot, Actions | |

Cuando BlueCaster ha cargado el firmware con WinUSB, la etiqueta indica **Cargado**, o **No cargado** si la carga falló. La etiqueta muestra también **Abrir página de descarga**, **Abrir carpeta de firmware** y una línea que dice de dónde viene el firmware.

### Opción Chip Bluetooth {#bluetooth-chip-setting}

La lista **Chip Bluetooth** de la pantalla **Adaptador** decide si BlueCaster ejecuta la inicialización de Realtek (carga del firmware) en el adaptador:

| Opción | Significado |
|:-------|:--------|
| **Automático** (predeterminado) | Se decide según el adaptador detectado cada vez que se inicia BlueCaster. Un adaptador Realtek conocido recibe su chip; los demás adaptadores no reciben la inicialización de Realtek |
| **No Realtek** | No ejecuta nunca la inicialización de Realtek. Úsela para adaptadores Intel, Broadcom, CSR y otros si Automático no reconoce el suyo |
| **RTL8761BU**, **RTL8822CU**, ... | Ese chip Realtek. Necesario para un adaptador basado en Realtek que Automático no reconoce (un producto OEM con su propio VID:PID). La línea de estado indica si los archivos `.bin` del chip están en la carpeta de firmware |
| **Custom** | Usa `custom_fw.bin` y `custom_config.bin` de la carpeta de firmware |

{: .warning }
No elija un chip Realtek ni Custom para un adaptador que no sea Realtek. BlueCaster intentaría cargarle firmware de Realtek, y es posible que el adaptador no llegue a iniciarse.

### Descarga manual {#manual-download}

1. Descargue los archivos `.bin` de firmware y de configuración de su chipset desde [linux-firmware/rtl_bt](https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/tree/rtl_bt) (p. ej., `rtl8761bu_fw.bin` y `rtl8761bu_config.bin`).
2. Coloque ambos archivos en la carpeta de firmware de BlueCaster (`%APPDATA%\BlueCaster\firmware`, que también abre **Abrir carpeta de firmware**).

{: .note }
Estos archivos de firmware son binarios propietarios de Realtek distribuidos a través del proyecto linux-firmware. No se incluyen en este repositorio. Consulte [WHENCE](https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/tree/WHENCE) para conocer las condiciones de redistribución.

---

## Adaptadores recomendados {#adapters}

Por lo general, los adaptadores USB Bluetooth 5.0+ funcionan mejor con códecs de alta tasa de bits como LDAC. Los adaptadores y auriculares que se han usado realmente con BlueCaster, con sus códecs e informes, figuran en [Hardware verificado](hardware).

| Chipset | Productos de ejemplo | Firmware | Notas |
|:--------|:-----------------|:---------|:------|
| Realtek | TP-Link UB500, RTL8761BU | Del controlador de Windows de Realtek si está instalado; si no, descárguelo (consulte [Firmware](#firmware)) | El más probado |
| Realtek | RTL8852BD (`0BDA:B853`), RTL8852BT, RTL8922A | Se lee del controlador Bluetooth de Windows de Realtek (p. ej. `rtl8852bd_mp_chip_new.dat`), así que no desinstale ese controlador. O coloque en la carpeta de firmware el archivo que indica el registro | Aún no se ha probado en el hardware |
| CSR | Adaptadores CSR8510 genéricos | No necesita | Funcionan sin más |
| Barrot | Adaptadores Bluetooth 5.3 / 5.4 / 6.0 (`33FA:0001`, `33FA:0010`, `33FA:0012`) | No necesita (funciona con el firmware de su ROM) | Por ahora, dos informes de usuarios |
| Marvell | Integrado en Microsoft Surface Pro / Surface Book (88W8897) | Sin archivos: el controlador de Wi-Fi carga también el firmware de Bluetooth, así que mantenga el Wi-Fi activado | Aún no se ha probado en el hardware |
| Actions | Adaptadores ATS2851 (`10D7:B012`) | No necesita (funciona con el firmware de su ROM) | El adaptador anuncia comandos que no admite; BlueCaster los oculta. Aún no se ha probado en el hardware |
| Broadcom | ASUS BT400 (BCM20702) y otros adaptadores y módulos de portátil BCM20702 / BCM20703 / BCM43142 | Funciona con el firmware de su ROM. Parche opcional: consulte [Detalles de Broadcom](#broadcom-details) | BlueCaster también detecta los adaptadores que indican la clase de fabricante `FF/01/01` en lugar de la clase Bluetooth `E0/01/01` (adaptadores OEM BCM20702) |
| Intel | Intel 7260 / 3160 / 7265 / 3165 / 3168 / 8260 / 8265 / 9260 / AX200 / AX201 / AX210 / AX211 | En modo bootloader: `ibt-*.sfi` + `ibt-*.ddc`. Consulte [Detalles de Intel](#intel-details) | La lectura de los archivos desde el controlador de Intel aún no se ha probado en el hardware |
| MediaTek | MT7925, MT7927, MT7922, MT7921, MT7902 (tarjetas Wi-Fi como la AMD RZ717, RZ738, RZ616, RZ608) | El `BT_RAM_CODE_MT*_hdr.bin` del chip (p. ej. `BT_RAM_CODE_MT7925_1_1_hdr.bin`). Se lee del controlador Bluetooth de Windows de MediaTek si está instalado; si no, el archivo de `mediatek/` de linux-firmware que indica el registro | El MT7927 aún no se ha probado en el hardware |
| Qualcomm | QCA61x4, QCA9377 (ROME), WCN6855 (FastConnect 6900), WCN785x (FastConnect 7800) | El rampatch y el NVM del chip (p. ej. `AthrBT_0x00000302.dfu` y `ramps_0x00000302_48.dfu`). Se leen del controlador Bluetooth de Windows de Qualcomm si está instalado; si no, los archivos de `qca/` de linux-firmware que indica el registro (`rampatch_usb_*.bin`, `nvm_usb_*.bin`) | Aún no se ha probado en el hardware |
| MediaTek | MT7663 | El archivo de parche del chip (p. ej. `mt7663_patch_e2_hdr.bin`). Se lee del controlador Bluetooth de Windows de MediaTek si está instalado; si no, el archivo que indica el registro | Aún no se ha probado en el hardware |
| Qualcomm Atheros | AR3012 y otros chips AR30xx (Bluetooth 4.0 en portátiles antiguos) | Los archivos de parche y de configuración del chip (p. ej. `AthrBT_0x31010000.dfu` y `ramps_0x31010000_40.dfu`). Se leen del controlador Bluetooth de Windows de Qualcomm Atheros si está instalado; si no, los archivos que indica el registro | Aún no se ha probado en el hardware |
| MediaTek, Qualcomm | Chips MediaTek más antiguos (como el MT7630 y el MT7650), otros chips Qualcomm (QCA6290) | – | No compatibles: necesitan cargadores de firmware que BlueCaster no tiene ([ayude a añadir uno](chip-support)) |

Los archivos de linux-firmware o los que indica el registro van en la carpeta de firmware.

### Elegir entre varios adaptadores {#choosing-between-several-adapters}

Si varios adaptadores tienen WinUSB, BlueCaster usa el primero que encuentra. Para usar otro, pulse **Usar este adaptador** en su tarjeta, en la pantalla **Adaptador**. El adaptador que se usa aparece marcado como **En uso**.

### Detalles de Broadcom {#broadcom-details}

- Si está instalado el controlador Bluetooth de Windows de Broadcom, BlueCaster carga al iniciar el parche de ese controlador.
- Un archivo PatchRAM `.hcd` (p. ej. `BCM20702A1-0b05-17cb.hcd`) en la carpeta de firmware tiene prioridad.
- Si falla el parche del controlador, BlueCaster le pide que desconecte el adaptador y lo vuelva a conectar. Después, BlueCaster deja de cargar el parche del controlador en ese adaptador.
- El parche del controlador aún no se ha probado en el hardware.

### Detalles de Intel {#intel-details}

- En modo bootloader (p. ej. tras un arranque en frío), el adaptador necesita los archivos `ibt-*.sfi` + `ibt-*.ddc` correspondientes. El registro indica cuáles, p. ej. `ibt-0180-0041.sfi`.
- BlueCaster lee estos archivos del controlador Bluetooth de Windows de Intel si ese controlador está instalado. Si no, tome los archivos de `intel/` de linux-firmware y colóquelos en la carpeta de firmware.
- Los 7260 / 3160 / 7265 / 3165 / 3168 funcionan desde la ROM y no necesitan archivos. Si el parche `ibt-hw-*.bseq` correspondiente está en la misma carpeta, se aplica.
