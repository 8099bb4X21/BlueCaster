---
title: Einrichtung
layout: default
parent: Startseite
nav_order: 1
---

# Einrichtung
{: .no_toc }

## Inhalt
{: .no_toc .text-delta }

1. TOC
{:toc}

---

## Voraussetzungen

- **Windows 10 / 11** (x64 oder ARM64)
- **Ein USB-Bluetooth-Adapter für BlueCaster**:
  - Ein separater Dongle wird empfohlen.
  - Ein eingebauter USB-Adapter funktioniert auch, dann hat Windows aber kein eigenes Bluetooth mehr (siehe [Schritt 2](#winusb)).

[Zadig](https://zadig.akeo.ie/) brauchen Sie nicht mehr: BlueCaster weist dem Adapter den WinUSB-Treiber selbst zu. Zadig funktioniert aber weiterhin (siehe [Stattdessen Zadig verwenden](#zadig)).

## BlueCaster installieren

Jedes [Release](https://github.com/SeiyaFunaokaJP/BlueCaster/releases) gibt es in zwei Varianten mit denselben Dateien.

| | Installationsprogramm | Portabel |
|:--|:--|:--|
| Datei (x64) | `BlueCaster-<version>-win64-setup.exe` | `BlueCaster-<version>-win64-portable.zip` |
| Datei (ARM64) | `BlueCaster-<version>-arm64-setup.exe` | `BlueCaster-<version>-arm64-portable.zip` |
| Starten | Startmenüeintrag **BlueCaster** | An beliebiger Stelle entpacken und `bluecaster.exe` starten |
| Updates | Direkt in der App installieren (**Einstellungen > Updates > Jetzt aktualisieren**) | Die App weist nur auf Updates hin |
| Speicherort der Programme | `%LOCALAPPDATA%\BlueCaster\` | Dort, wo Sie entpacken |

- **Installationsprogramm**: Installiert für den aktuellen Benutzer ohne Administratorrechte und legt einen Startmenüeintrag und ein Deinstallationsprogramm an. Der Programmordner enthält die drei Programme, das Deinstallationsprogramm und einen Ordner `licenses\` mit den Lizenztexten.
- **Portabel**: Lassen Sie die drei Programme (`bluecaster.exe`, `bluecaster-core.exe`, `bluecaster-driver.exe`) im selben Ordner.
- **Einstellungen**: Beide Varianten speichern Einstellungen, Profile, Link Keys und Firmware in `%APPDATA%\BlueCaster`. Sie können also zwischen ihnen wechseln.

{: .warning }
Bei der Deinstallation wird `%APPDATA%\BlueCaster` gelöscht, es sei denn, Sie schalten **Benutzerdaten löschen** aus. Eine stille Deinstallation behält den Ordner.

### Umstieg von v1 {#from-v1}

Führen Sie das Installationsprogramm über v1 aus. Profile, Kopfhörer-Kopplungen und Firmwaredateien werden übernommen. Sie müssen die Kopfhörer also nicht erneut koppeln.

- Die Seite **Bereit zur Installation** nennt die früheren Versionen, die zuerst deinstalliert werden (v1 oder eine beliebige 2.0.x).
- Läuft v1 noch, fordert das Installationsprogramm Sie auf, es zu schließen.
- Das Installationsprogramm deinstalliert v1, behält aber den Einstellungsordner.
- Ein Adapter, der bereits WinUSB hat (über Zadig), behält es.
- War **Mit Windows starten** eingeschaltet, startet Windows jetzt v2.
- Beim ersten Start kopiert v2 die Einstellungen von v1 nach `%APPDATA%\BlueCaster\backup\v1\`, bevor es sie einliest.

### Update von 2.0.x (A2DP Windows Bridge) {#from-2x}

BlueCaster 3.0.0 ist der neue Name von A2DP Windows Bridge. Führen Sie das Installationsprogramm von 3.0.0 über der installierten 2.0.x aus: Das Setup entfernt die alte Version automatisch und behält Ihre Einstellungen.

- Der Startmenüeintrag und der Eintrag für **Mit Windows starten** heißen danach „BlueCaster“.
- Beim ersten Start benennt 3.0.0 den Ordner `%APPDATA%\A2DPWB` in `%APPDATA%\BlueCaster` um und sortiert die Dateien in Unterordner (siehe [Einstellungen und Dateien](architecture#settings-and-files)).
- `backup\v2\` enthält eine Kopie der Einstellungen und Kopplungen von 2.0.x. Um zu 2.0.2 zurückzukehren, kopieren Sie diese Dateien zurück nach `%APPDATA%\A2DPWB`.
- Die Kopfhörer zeigen möglicherweise weiterhin den alten Bluetooth-Namen „A2DPWB“ an, bis Sie sie erneut koppeln.

## Schritt 1: Einrichtung beim ersten Start {#first-run}

Der **Einrichtungsassistent** führt Sie in vier Schritten von einem neuen Adapter zur ersten Verbindung. Stecken Sie den USB-Bluetooth-Adapter ein und starten Sie BlueCaster.

- Der Assistent öffnet sich beim ersten Start: wenn es noch kein Audiogerät gibt oder keinen Adapter mit WinUSB.
- Nachdem Sie den Assistenten abgeschlossen oder übersprungen haben, öffnet er sich nicht mehr automatisch. Geräte fügen Sie dann unter **Start** oder **Audiogeräte** hinzu.
- **Später einrichten** überspringt die restlichen Schritte. **Einstellungen > Einrichtung ausführen** öffnet den Assistenten erneut.

### 1. Adapter auswählen

- Der Schritt zeigt die gefundenen USB-Bluetooth-Adapter. Fehlt Ihrer, stecken Sie ihn ein und klicken Sie auf **Aktualisieren**.
- Ein grünes **Unterstützt** oder ein rotes **Nicht unterstützt** zeigt, ob BlueCaster den jeweiligen Adapter verwenden kann.
- Nicht unterstützte Adapter werden angezeigt, lassen sich aber nicht auswählen.

### 2. Treiber und Firmware

Der Schritt zeigt, was er tun wird. **Diesen Adapter einrichten** führt dann Folgendes aus:

- BlueCaster ersetzt den Treiber des Adapters durch WinUSB. Windows fragt nach Administratorrechten (siehe [Schritt 2](#winusb)).
- BlueCaster lädt die Realtek-Firmwaredateien herunter, die der Adapter braucht (siehe [Firmware](#firmware)).

Firmware, die BlueCaster nicht herunterladen kann, kopieren Sie von Hand in den Firmware-Ordner.

{: .warning }
Hat Windows Geräte über diesen Adapter gekoppelt (etwa eine Tastatur oder Maus am eingebauten Adapter), nennt **Diesen Adapter einrichten** diese Geräte zuerst. Solange BlueCaster den Adapter verwendet, funktionieren sie in Windows nicht mehr. Mit **Abbrechen** bleiben sie funktionsfähig.

- Geräte mit eigenem USB-Empfänger sind nicht betroffen.
- Um die übrigen Geräte zu behalten, verwenden Sie BlueCaster mit einem separaten USB-Adapter.
- Auch **Durch WinUSB-Treiber ersetzen** auf der Seite **Adapter** nennt diese Geräte.

### 3. Audiogeräte finden

Die Suche startet automatisch.

1. Versetzen Sie das Audiogerät in den Kopplungsmodus.
2. Klicken Sie daneben auf **Verbinden**, oder geben Sie seine Adresse ein und klicken Sie auf **Verwenden**.
3. BlueCaster speichert das Gerät mit dem besten Codec, den es unterstützt (Automatisch), und verbindet sich.
4. Das Gerät erscheint unter **Gekoppelte Geräte** mit einem Statuspunkt, und die Suche stoppt.

- **Gerät hinzufügen** trennt das Gerät und startet die Suche nach einem weiteren Gerät. Das erste Gerät bleibt gespeichert. Ein falsches Gerät können Sie unter **Gekoppelte Geräte** entfernen.
- **Kopplungen aus Windows übernehmen** erscheint, wenn Windows Geräte über diesen Adapter gekoppelt hat. Die Schaltfläche **Übernehmen** listet diese Geräte auf, alle angehakt (siehe [Schritt 3](#headphones)).
- **Weiter** funktioniert auch ohne Gerät. Audiogeräte können Sie später unter **Audiogeräte** hinzufügen.
- Den Codec können Sie später unter **Codecs** ändern.

#### Virtuelle Kabel

Neue Geräte nehmen das **Hi-Fi Cable** auf, wenn es installiert ist, sonst VB-CABLE.

| Kabel | Empfohlen für | In der Einrichtung |
|:--|:--|:--|
| Hi-Fi Cable | Ton (geringste Verzögerung) | **Herunterladen** öffnet die Seite von VB-Audio |
| VB-CABLE | Das Mikrofon des Kopfhörers | **Installieren** lädt das VB-CABLE-Paket von VB-Audio herunter (1,3 MB) und installiert es |

- Fehlt ein Kabel, zeigt der Schritt eine Warnung. **Mehr erfahren** listet dort beide Kabel auf.
- Beim Installieren von VB-CABLE fragt Windows nach Administratorrechten. Erscheint die Abfrage nicht, starten Sie Windows neu.
- Bei einem installierten Kabel steht stattdessen **Deinstallieren**.
- Findet BlueCaster später zum ersten Mal ein Kabel:
  - Geräte mit **Standardgerät** nehmen dieses Kabel auf (VB-CABLE nur, solange das Hi-Fi Cable nicht installiert ist).
  - Geräte, deren Mikrofon keine funktionierende Ausgabe hat, geben das Mikrofon an dieses Kabel aus.

{: .note }
Beide Kabel sind Donationware von VB-Audio ([vb-cable.com](https://vb-cable.com/)), wie auch unter **Info** vermerkt. BlueCaster enthält VB-CABLE nicht, und Spenden gehen an VB-Audio. Unternehmen und andere Organisationen benötigen laut VB-Audio eine Lizenz pro Installation ([Lizenzierung](https://vb-audio.com/Services/licensing.htm)).

### 4. Allgemeine Einstellungen

- Design, **Start**, **Benachrichtigungen** und Update-Prüfung: dieselben Einstellungen wie unter Einstellungen.
- Änderungen werden sofort gespeichert.
- Die erste Einrichtung schaltet **Mit Windows starten** und **Im Infobereich starten** ein.

## Schritt 2: WinUSB dem Adapter zuweisen {#winusb}

BlueCaster kommuniziert über WinUSB, den in Windows enthaltenen generischen USB-Treiber, direkt mit dem USB-Bluetooth-Adapter. Wir empfehlen einen **eigenen Adapter**. Dann funktioniert Ihr integriertes Bluetooth in Windows weiterhin wie gewohnt.

Im Einrichtungsschritt **Treiber und Firmware** erledigt **Diesen Adapter einrichten** die Schritte 2 bis 4. Von Hand gehen Sie so vor:

1. Öffnen Sie die Seite **Adapter**.
2. Beim **Treiber** des Adapters steht **Originaltreiber** (oder **Kein Treiber**). Das ist der Treiber von Windows oder vom Hersteller, den WinUSB ersetzt. Klicken Sie auf **Durch WinUSB-Treiber ersetzen**.
3. Lesen Sie die Bestätigung und fahren Sie fort. Windows fragt nach Administratorrechten (UAC).
4. Beim Treiber steht jetzt **WinUSB-Treiber**.

Kann Windows WinUSB nicht sofort laden (weil der Adapter in Gebrauch ist), meldet BlueCaster das, und in der Treiberzeile steht **Neu einstecken oder Windows neu starten**.

- Ziehen Sie den Adapter ab und stecken Sie ihn wieder ein. Bei einem eingebauten Adapter starten Sie Windows neu.
- Bis dahin schlägt das Verbinden fehl, und im Protokoll steht `failed to initialize WinUSB (error 50)`.

{: .warning }
Solange WinUSB zugewiesen ist, sieht das Windows-Bluetooth den Adapter nicht mehr. Geräte, die über diesen Adapter mit Windows gekoppelt sind, funktionieren erst wieder, wenn der Treiber wiederhergestellt ist. Verwenden Sie für normale Peripheriegeräte (Tastatur, Maus usw.) Ihr integriertes Bluetooth.

{: .warning }
Sie können BlueCaster auch einen eingebauten Adapter überlassen, der ein USB-Gerät ist (bei vielen Notebooks ein Realtek-Adapter). Dann hat der PC aber **überhaupt kein Windows-Bluetooth mehr** (Bluetooth-Einstellungen, Mäuse, Tastaturen, andere Audiogeräte), bis Sie den Treiber wiederherstellen.

### Den Adapter an Windows zurückgeben

**Originaltreiber wiederherstellen** auf der Seite **Adapter** gibt den Adapter an Windows zurück.

- Windows wählt wieder seinen eigenen Treiber (normalerweise den Bluetooth-Treiber), und der Adapter funktioniert mit dem Windows-Bluetooth.
- BlueCaster kann erst wieder über den Adapter streamen, wenn WinUSB erneut zugewiesen ist.
- Windows verwendet immer nur einen Bluetooth-Adapter gleichzeitig. Ist ein anderer Adapter aktiv, meldet BlueCaster das nach der Wiederherstellung. Um diesen Adapter in Windows zu verwenden, deaktivieren Sie den anderen im Geräte-Manager und stecken diesen ab und wieder ein.

Kopfhörer, die BlueCaster erneut gekoppelt hat, haben einen neuen Schlüssel. Bei Kopfhörern, die Windows über diesen Adapter gekoppelt hatte, übergibt die Wiederherstellung den neuen Schlüssel an Windows. Die Kopfhörer verbinden sich dort also ohne erneutes Koppeln.

{: .note }
**Einschränkung:** Übergeben werden nur klassische Kopplungen, keine LE-Schlüssel. Ein Gerät, das Windows über LE (LE Audio) nutzt, müssen Sie in Windows erneut koppeln. Im Entwicklermodus können Sie die Übergabe von LE-Schlüsseln ausprobieren: **Entwickler > Debug**.

### Bei der Deinstallation

Eine Seite des Deinstallationsassistenten bietet diese Optionen:

| Option | Wirkung | Standard |
|:--|:--|:--|
| **Den ursprünglichen Bluetooth-Treiber wiederherstellen** | Wie **Originaltreiber wiederherstellen**, für jeden Adapter, den BlueCaster auf WinUSB umgestellt hat. Eine Abfrage nach Administratorrechten | Ein |
| **Benutzerdaten löschen** | Löscht Einstellungen, Codecs, Kopplungen und Firmware in `%APPDATA%\BlueCaster` sowie Einstellungen, die sich das Fenster merkt, etwa **Nur unterstützte Codecs anzeigen** | Ein |
| **VB-CABLE entfernen** | Entfernt VB-CABLE. Nur sichtbar, wenn VB-CABLE installiert ist | Aus, da andere Apps es nutzen können |
| **Hi-Fi Cable entfernen** | Entfernt das Hi-Fi Cable. Nur sichtbar, wenn das Kabel installiert ist | Aus, da andere Apps es nutzen können |

- Wurden alle Adapter mit WinUSB über Zadig oder v1 eingerichtet, hat BlueCaster keine Aufzeichnung dazu. **Den ursprünglichen Bluetooth-Treiber wiederherstellen** wird dann angezeigt, ist aber ausgeschaltet. Schalten Sie die Option ein, wählt Windows den Treiber für diese Adapter.
- Updates behalten WinUSB bei, ebenso eine stille Deinstallation (`/S`).
- Die Kabel werden ohne das Setup-Fenster von VB-Audio entfernt, nachdem Windows nach Administratorrechten gefragt hat.
- Anschließend sucht Windows nach geänderter Hardware, damit das Kabel aus der Sound-Liste verschwindet. Ein Neustart wird nur angeboten, wenn das Kabel dort noch aufgeführt ist.

### Stattdessen Zadig verwenden {#zadig}

Ein mit [Zadig](https://zadig.akeo.ie/) installierter WinUSB-Treiber funktioniert genauso gut:

1. Öffnen Sie Zadig und wählen Sie **Options > List All Devices**.
2. Wählen Sie Ihren USB-Bluetooth-Adapter in der Dropdown-Liste aus.
3. Wählen Sie **WinUSB** als Zieltreiber und klicken Sie auf **Replace Driver**.

### Von Hand im Geräte-Manager {#device-manager}

Sie können dasselbe von Hand im Geräte-Manager von Windows erledigen (Rechtsklick auf **Start** > **Geräte-Manager**), wenn:

- der Adapter in der Liste von BlueCaster fehlt,
- eine Schaltfläche auf der Seite **Adapter** fehlschlägt oder
- Ihr Adapter sich anders verhält als andere Adapter derselben Art.

Für beide Aufgaben brauchen Sie Administratorrechte. Die Menünamen können je nach Windows-Version leicht abweichen.

**Durch WinUSB-Treiber ersetzen**

1. Suchen Sie den Adapter. Normalerweise steht er unter **Bluetooth** mit seinem eigenen Namen (zum Beispiel „TP-Link Bluetooth USB Adapter“) oder mit einem gelben Warnzeichen, wenn sein Treiber nicht starten konnte.
   - Mit **Ansicht > Geräte nach Verbindung** können Sie ihn leichter vom eingebauten Bluetooth des PCs unterscheiden.
   - Lassen Sie das eingebaute Bluetooth unverändert, es sei denn, Sie möchten es BlueCaster überlassen.
2. Rechtsklick auf den Adapter > **Treiber aktualisieren** > **Auf meinem Computer nach Treibern suchen** > **Aus einer Liste verfügbarer Treiber auf meinem Computer auswählen**.
3. Fragt Windows nach einem Gerätetyp, wählen Sie **USB-Geräte**.
4. Deaktivieren Sie **Kompatible Hardware anzeigen**. Wählen Sie den Hersteller **WinUsb-Gerät** und das Modell **WinUsb-Gerät**, klicken Sie auf **Weiter** und bestätigen Sie die Warnung.
5. Der Adapter erscheint jetzt als **WinUsb-Gerät** unter **USB-Geräte**. Starten Sie BlueCaster neu (oder öffnen Sie die Seite **Adapter** erneut). BlueCaster verwendet den Adapter dann genauso wie nach Zadig.

**Den ursprünglichen Treiber wiederherstellen**

1. Klicken Sie unter **USB-Geräte** mit der rechten Maustaste auf den Adapter (**WinUsb-Gerät**) > **Gerät deinstallieren**.
   - Stammt der WinUSB-Treiber von Zadig, aktivieren Sie zusätzlich **Versuchen, den Treiber für dieses Gerät zu entfernen**. Sonst wählt Windows wieder den Treiber von Zadig.
2. Ziehen Sie den Adapter ab und stecken Sie ihn wieder ein (oder wählen Sie **Aktion > Nach geänderter Hardware suchen**). Windows installiert seinen eigenen Treiber, und der Adapter erscheint unter **Bluetooth**.
3. Zeigt der Adapter dort stattdessen ein gelbes Warnzeichen (sein Treiber konnte nicht starten, zum Beispiel Code 31), funktioniert der Treiber des Herstellers mit diesem Adapter nicht. Dann haben Sie zwei Möglichkeiten:
   - Rechtsklick > **Treiber aktualisieren** > **Auf meinem Computer nach Treibern suchen** > **Aus einer Liste verfügbarer Treiber auf meinem Computer auswählen** > **Generischer Bluetooth-Adapter**, oder
   - wie oben wieder WinUSB zuweisen, um den Adapter mit BlueCaster zu verwenden.

## Schritt 3: Kopfhörer finden {#headphones}

**Geräte suchen** (unter **Audiogeräte**) findet Kopfhörer in der Nähe über den USB-Adapter. Versetzen Sie die Kopfhörer vorher in den Kopplungsmodus.

- Die Suche läuft 30 Sekunden lang und zeigt Geräte an, sobald sie antworten.
- In der Einrichtung startet die Suche automatisch und läuft, bis:
  - ein Gerät verbunden ist (**Gerät hinzufügen** trennt es und setzt die Suche fort),
  - Sie auf **Suche beenden** klicken oder
  - Sie die Einrichtung schließen.
- Geräte, mit denen BlueCaster schon einmal gekoppelt war, sind als **Gekoppelt** gekennzeichnet.

### Die Adresse von Hand eingeben

Findet die Suche die Kopfhörer nicht, geben Sie ihre Bluetooth-Adresse unter **Manuell:** ein und klicken Sie auf **Verwenden**.

BlueCaster formatiert eingegebene oder eingefügte Adressen automatisch. `AA:BB:CC:DD:EE:FF`, `aa-bb-cc-dd-ee-ff`, `AABBCCDDEEFF` und `AA BB CC DD EE FF` werden alle zu `AA:BB:CC:DD:EE:FF`.

**Über die Windows-Einstellungen** (wenn die Kopfhörer mit dem integrierten Bluetooth des PCs gekoppelt wurden):
1. Öffnen Sie **Einstellungen > Bluetooth und Geräte**.
2. Klicken Sie auf Ihr Audiogerät.
3. Klicken Sie auf **Eigenschaften**.
4. Dort steht die Bluetooth-Adresse (Format: `AA:BB:CC:DD:EE:FF`).

**Über die Befehlszeile** (beenden Sie BlueCaster vorher über Infobereich > **Beenden**):
```
bluecaster-core.exe --cli --scan
```

### Kopplungen aus Windows übernehmen

Kopfhörer, die Windows über diesen Adapter gekoppelt hat, bevor er WinUSB erhielt, können diese Kopplung behalten.

- **Kopplungen aus Windows übernehmen** erscheint im Geräteschritt der Einrichtung, wenn es solche Geräte gibt.
- Die Schaltfläche listet die Geräte auf, alle angehakt, und übernimmt die angehakten. Diese verbinden sich dann ohne Kopplungsmodus.
- Windows fragt dabei nach Administratorrechten.
- Ein solches Gerät ist meist nicht im Kopplungsmodus und erscheint daher nicht in der Suche.
- Erscheint das Gerät doch, oder geben Sie seine Adresse ein, warnen **Verbinden** und **Hinzufügen** zuerst, dass Windows es gekoppelt hat. **Trotzdem hinzufügen** koppelt es erneut als neues Gerät.

### Standardwerte

Neue Kopfhörer starten mit diesen Standardwerten, die den besten Klang liefern:

- Codec: **Automatisch** (**Codecs**)
- Ausgabequelle: der Systemton (**Audiogeräte**)

Alles Weitere finden Sie unter [Verwendung](usage).

---

## Firmware (Realtek-Adapter) {#firmware}

USB-Bluetooth-Adapter mit Realtek-Chip (z. B. TP-Link UB500, RTL8761BU-Dongles) benötigen eine proprietäre Firmware.

- CSR-Adapter benötigen keine Firmware.
- Intel-, MediaTek-MT79xx-, Qualcomm- und Broadcom-Adapter benötigen eventuell eigene Firmwaredateien, siehe [Empfohlene Adapter](#adapters).
- BlueCaster erkennt den Chipsatz des Adapters und zeigt an, welche Firmwaredateien benötigt werden.

{: .note }
Ohne Firmware lässt sich ein Realtek-Adapter trotzdem öffnen und antwortet mit seinem ROM-Code. Er wirkt also in Ordnung. Verbinden oder Streamen schlägt aber fehl, und BlueCaster meldet, dass die Firmware nicht geladen ist. Ein Adapter behält die in einer früheren Sitzung hochgeladene Firmware, bis er keinen Strom mehr hat. Auch nach dem Entfernen der Dateien kann der Adapter daher weiter funktionieren, bis der PC neu startet oder der Adapter abgezogen wird.

### In der App (geführter Download)

Die Seite **Adapter** (und der Einrichtungsschritt **Treiber und Firmware**) zeigt den Firmwarestatus des Adapters an:

| Status | Bedeutung |
|:--|:--|
| **Firmware OK** | Die Firmwaredateien sind vorhanden |
| **Keine Realtek-Dateien nötig** | Ein Adapter, den BlueCaster nicht erkennt, mit dem Chip auf **Nicht Realtek** |
| **Firmware nicht gefunden** | Dateien fehlen. Der Status nennt die benötigten Dateinamen |

So ergänzen Sie fehlende Dateien:

1. Klicken Sie auf **Downloadseite öffnen**. Die Seite [linux-firmware/rtl_bt](https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/tree/rtl_bt) öffnet sich im Browser.
2. Laden Sie die benötigten `.bin`-Dateien herunter.
3. Klicken Sie auf **Firmware-Ordner öffnen** und legen Sie die Dateien dort ab.

#### Automatischer Download

Für die Chips in der Liste **Bluetooth-Chip** erledigt **Firmware herunterladen** das für Sie. Nach Ihrer Bestätigung:

1. lädt BlueCaster die Dateien von linux-firmware (kernel.org) herunter,
2. prüft jede Datei gegen die erwartete SHA-256-Prüfsumme und
3. speichert sie im Firmware-Ordner.

- Hat linux-firmware für einen Chip keine Config-Datei, speichert BlueCaster eine leere `_config.bin`, und der Chip verwendet seine eigenen Einstellungen.
- Die Dateien sind nicht Teil von BlueCaster. Sie werden nur heruntergeladen, wenn Sie es veranlassen.

#### RTL8761B mit dem Windows-Treiber von Realtek

Ein RTL8761B-Adapter (z. B. TP-Link UB500) braucht keinen Download, wenn der Windows-Treiber von Realtek auf dem PC installiert ist.

- BlueCaster verwendet dann die Firmware aus diesem Treiber. Der Treiber bleibt nach der Umstellung auf WinUSB installiert.
- Um eine andere Firmware zu laden, etwa die von Linux, wählen Sie auf der Seite **Adapter** im Firmware-Bereich des Adapters **Eigene Firmware verwenden**. BlueCaster lädt dann die Dateien im Firmware-Ordner.
- Mit **Firmware des Treibers verwenden** wechseln Sie zurück.

#### Andere Hersteller

Bei Adaptern anderer Hersteller gibt es keine Auswahl **Bluetooth-Chip**. Stattdessen zeigt ein Etikett, woher die Firmware kommt:

| Etikett | Hersteller | Hinweise |
|:--|:--|:--|
| **Aus dem Treiber von MediaTek** | MediaTek | Aus dem Windows-Treiber des Herstellers gelesen, der nach der Umstellung auf WinUSB installiert bleibt |
| **Aus dem Treiber von Qualcomm** | Qualcomm | Aus dem Windows-Treiber des Herstellers gelesen, der nach der Umstellung auf WinUSB installiert bleibt |
| **Aus dem WLAN-Treiber** | Marvell | WLAN eingeschaltet lassen |
| **Aus dem Firmware-Ordner** | Intel | Mit **Downloadseite öffnen**, **Firmware-Ordner öffnen** und **Einrichtungsanleitung** |
| **Optional** | Broadcom | Die `.hcd`-Datei von Broadcom |
| **Nicht nötig** | CSR, Barrot, Actions | |

Hat BlueCaster die Firmware über WinUSB geladen, steht auf dem Etikett **Geladen**, oder **Nicht geladen**, wenn das Laden fehlgeschlagen ist. Daneben stehen **Downloadseite öffnen**, **Firmware-Ordner öffnen** und eine Zeile, woher die Firmware kommt.

### Einstellung Bluetooth-Chip

Die Liste **Bluetooth-Chip** auf der Seite **Adapter** legt fest, ob BlueCaster die Realtek-Initialisierung (Firmware-Upload) auf dem Adapter ausführt:

| Auswahl | Bedeutung |
|:--------|:----------|
| **Automatisch** (Standard) | Wird bei jedem Start von BlueCaster anhand des erkannten Adapters entschieden. Ein bekannter Realtek-Adapter erhält seinen Chip, jeder andere Adapter keine Realtek-Initialisierung |
| **Nicht Realtek** | Führt nie eine Realtek-Initialisierung aus. Verwenden Sie diese Option für Intel-, Broadcom-, CSR- und andere Adapter, falls Automatisch Ihren Adapter nicht erkennt |
| **RTL8761BU**, **RTL8822CU**, ... | Der jeweilige Realtek-Chip. Nötig für einen Adapter mit Realtek-Chip, den Automatisch nicht erkennt (ein OEM-Produkt mit eigener VID:PID). Die Statuszeile zeigt, ob die zugehörigen `.bin`-Dateien im Firmware-Ordner liegen |
| **Custom** | Verwendet `custom_fw.bin` und `custom_config.bin` aus dem Firmware-Ordner |

{: .warning }
Wählen Sie für einen Adapter ohne Realtek-Chip weder einen Realtek-Chip noch Custom. BlueCaster würde sonst versuchen, Realtek-Firmware auf den Adapter hochzuladen, und der Adapter startet dann möglicherweise nicht.

### Manueller Download

1. Laden Sie die Firmware- und Config-`.bin`-Dateien für Ihren Chipsatz von [linux-firmware/rtl_bt](https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/tree/rtl_bt) herunter (z. B. `rtl8761bu_fw.bin` und `rtl8761bu_config.bin`).
2. Legen Sie beide Dateien im Firmware-Ordner von BlueCaster ab (`%APPDATA%\BlueCaster\firmware`, auch über **Firmware-Ordner öffnen** erreichbar).

{: .note }
Diese Firmwaredateien sind proprietäre Realtek-Binärdateien, die über das Projekt linux-firmware verteilt werden. Sie sind nicht in diesem Repository enthalten. Die Bedingungen für die Weitergabe finden Sie in [WHENCE](https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/tree/WHENCE).

---

## Empfohlene Adapter {#adapters}

USB-Bluetooth-Adapter ab Bluetooth 5.0 eignen sich im Allgemeinen am besten für Codecs mit hoher Bitrate wie LDAC. Welche Adapter und Kopfhörer tatsächlich mit BlueCaster im Einsatz waren, mit Codecs und Berichten, finden Sie unter [Geprüfte Hardware](hardware).

| Chipsatz | Beispielprodukte | Firmware | Hinweise |
|:---------|:-----------------|:---------|:---------|
| Realtek | TP-Link UB500, RTL8761BU | Aus dem Windows-Treiber von Realtek, falls installiert; sonst herunterladen (siehe [Firmware](#firmware)) | Am besten getestet |
| Realtek | RTL8852BD (`0BDA:B853`), RTL8852BT, RTL8922A | Aus dem Windows-Bluetooth-Treiber von Realtek gelesen (z. B. `rtl8852bd_mp_chip_new.dat`), lassen Sie diesen Treiber also installiert. Oder legen Sie die im Protokoll genannte Datei in den Firmware-Ordner | Noch nicht auf der Hardware getestet |
| CSR | Generische CSR8510-Dongles | Keine nötig | Funktioniert sofort |
| Barrot | Dongles mit Bluetooth 5.3, 5.4 oder 6.0 (`33FA:0001`, `33FA:0010`, `33FA:0012`) | Keine nötig (läuft mit der Firmware im ROM) | Bisher zwei Nutzerberichte |
| Marvell | Eingebaut in Microsoft Surface Pro / Surface Book (88W8897) | Keine Dateien: Der WLAN-Treiber lädt auch die Bluetooth-Firmware, lassen Sie WLAN daher eingeschaltet | Noch nicht auf der Hardware getestet |
| Actions | ATS2851-Dongles (`10D7:B012`) | Keine nötig (läuft mit der Firmware im ROM) | Der Adapter meldet Befehle, die er nicht unterstützt. BlueCaster blendet sie aus. Noch nicht auf der Hardware getestet |
| Broadcom | ASUS BT400 (BCM20702), andere Dongles und Laptop-Module mit BCM20702 / BCM20703 / BCM43142 | Läuft mit der Firmware im ROM. Optionaler Patch: siehe [Details zu Broadcom](#broadcom-details) | BlueCaster erkennt auch Adapter, die statt der Bluetooth-Klasse `E0/01/01` die Herstellerklasse `FF/01/01` melden (OEM-Dongles mit BCM20702) |
| Intel | Intel 7260 / 3160 / 7265 / 3165 / 3168 / 8260 / 8265 / 9260 / AX200 / AX201 / AX210 / AX211 | Im Bootloader-Modus: `ibt-*.sfi` + `ibt-*.ddc`. Siehe [Details zu Intel](#intel-details) | Das Auslesen aus dem Intel-Treiber ist noch nicht auf der Hardware getestet |
| MediaTek | MT7925, MT7927, MT7922, MT7921, MT7902 (WLAN-Karten wie AMD RZ717, RZ738, RZ616, RZ608) | Die Datei `BT_RAM_CODE_MT*_hdr.bin` des Chips (z. B. `BT_RAM_CODE_MT7925_1_1_hdr.bin`). Aus dem Windows-Bluetooth-Treiber von MediaTek gelesen, wenn installiert; sonst die im Protokoll genannte Datei aus linux-firmware `mediatek/` | Der MT7927 ist noch nicht auf der Hardware getestet |
| Qualcomm | QCA61x4, QCA9377 (ROME), WCN6855 (FastConnect 6900), WCN785x (FastConnect 7800) | Rampatch und NVM des Chips (z. B. `AthrBT_0x00000302.dfu` und `ramps_0x00000302_48.dfu`). Aus dem Windows-Bluetooth-Treiber von Qualcomm gelesen, wenn installiert; sonst die im Protokoll genannten Dateien aus linux-firmware `qca/` (`rampatch_usb_*.bin`, `nvm_usb_*.bin`) | Noch nicht auf der Hardware getestet |
| MediaTek | MT7663 | Die Patch-Datei des Chips (z. B. `mt7663_patch_e2_hdr.bin`). Aus dem Windows-Bluetooth-Treiber von MediaTek gelesen, wenn installiert; sonst die im Protokoll genannte Datei | Noch nicht auf der Hardware getestet |
| Qualcomm Atheros | AR3012 und andere AR30xx-Chips (Bluetooth 4.0 in älteren Laptops) | Die Patch- und die Konfigurationsdatei des Chips (z. B. `AthrBT_0x31010000.dfu` und `ramps_0x31010000_40.dfu`). Aus dem Windows-Bluetooth-Treiber von Qualcomm Atheros gelesen, wenn installiert; sonst die im Protokoll genannten Dateien | Noch nicht auf der Hardware getestet |
| MediaTek, Qualcomm | Ältere MediaTek-Chips (etwa der MT7630 und der MT7650), andere Qualcomm-Chips (QCA6290) | – | Nicht unterstützt: Sie benötigen Firmware-Loader, die BlueCaster nicht hat ([beim Hinzufügen helfen](chip-support)) |

Dateien aus linux-firmware oder aus dem Protokoll gehören in den Firmware-Ordner.

### Zwischen mehreren Adaptern wählen

Haben mehrere Adapter WinUSB, verwendet BlueCaster den ersten, den es findet. Um einen anderen zu verwenden, klicken Sie auf der Seite **Adapter** auf seiner Karte auf **Diesen Adapter verwenden**. Der verwendete Adapter ist mit **In Verwendung** markiert.

### Details zu Broadcom {#broadcom-details}

- Ist der Windows-Bluetooth-Treiber von Broadcom installiert, lädt BlueCaster beim Start den Patch aus diesem Treiber hoch.
- Eine PatchRAM-Datei `.hcd` (z. B. `BCM20702A1-0b05-17cb.hcd`) im Firmware-Ordner hat Vorrang.
- Schlägt der Treiber-Patch fehl, fordert BlueCaster Sie auf, den Adapter abzuziehen und wieder einzustecken. Danach lädt BlueCaster den Treiber-Patch nicht mehr auf diesen Adapter hoch.
- Der Treiber-Patch ist noch nicht auf der Hardware getestet.

### Details zu Intel {#intel-details}

- Im Bootloader-Modus (z. B. nach einem Kaltstart) braucht der Adapter die passenden Dateien `ibt-*.sfi` + `ibt-*.ddc`. Das Protokoll nennt sie, z. B. `ibt-0180-0041.sfi`.
- BlueCaster liest diese Dateien aus dem Windows-Bluetooth-Treiber von Intel, wenn dieser Treiber installiert ist. Andernfalls legen Sie die Dateien aus linux-firmware `intel/` in den Firmware-Ordner.
- 7260 / 3160 / 7265 / 3165 / 3168 laufen aus dem ROM und brauchen keine Dateien. Liegt der passende Patch `ibt-hw-*.bseq` im selben Ordner, wird er angewendet.
