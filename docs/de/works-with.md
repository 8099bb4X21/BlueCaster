---
title: Funktioniert mit
layout: default
parent: Startseite
nav_order: 2.6
---

# Funktioniert mit
{: .no_toc }

Apps und Werkzeuge anderer Anbieter, die laut ihren Autoren oder Nutzern in den Issues mit BlueCaster funktionieren.

{: .warning }
> Diese Werkzeuge sind **nicht Teil von BlueCaster**. Das BlueCaster-Projekt entwickelt, testet und unterstützt sie nicht. Sie stehen hier nur, weil jemand gemeldet hat, dass sie mit BlueCaster funktionieren.
>
> - Wir übernehmen keine Verantwortung, wenn ein Werkzeug nicht funktioniert, nach einem Update eines der beiden Programme nicht mehr funktioniert oder Probleme verursacht.
> - Beachten Sie Lizenz und Dokumentation des jeweiligen Projekts.
> - Melden Sie Probleme mit einem Werkzeug zuerst beim Projekt des Werkzeugs.

## Inhalt
{: .no_toc .text-delta }

1. TOC
{:toc}

## Apps und Werkzeuge

| Werkzeug | Was es mit BlueCaster tut | Voraussetzungen | Lizenz | Gemeldet von |
|:--|:--|:--|:--|:--|
| [EncoDeck](https://github.com/TIANLI0/EncoDeck) | Steuerung von Ohrhörern und Kopfhörern für OPPO, Sony, HUAWEI, Xiaomi und andere ([Details](#encodeck)) | EncoDeck 1.11.0 oder neuer | GPL-3.0 | Sein Autor, [#194](https://github.com/SeiyaFunaokaJP/BlueCaster/issues/194) |

### EncoDeck

- Steuerung von Ohrhörern und Kopfhörern: Akku, Geräuschunterdrückung, EQ und Gesten.
- Verbindet sich als zweiter Client mit der Pipe des Kerns. Darüber kann EncoDeck:
  - Streamstatus und Codec anzeigen,
  - Profile starten und stoppen,
  - die AVRCP-Lautstärke einstellen und
  - bei der WinUSB-Zuweisung helfen.
- Die Einstellungen der Ohrhörer laufen per RFCOMM-Passthrough über die Bluetooth-Verbindung von BlueCaster.
- Das RFCOMM-Passthrough erfordert BlueCaster 2.0.2-beta.10 oder neuer. Bisher wurde es nur im Emulator ausprobiert.

## Ein Werkzeug hinzufügen

Haben Sie ein Werkzeug entwickelt oder gefunden, das mit BlueCaster funktioniert? Schreiben Sie uns in einem [Issue](https://github.com/SeiyaFunaokaJP/BlueCaster/issues):

- Name und Link,
- Lizenz,
- was das Werkzeug mit BlueCaster tut und
- welche Versionen Sie ausprobiert haben.

Ein Eintrag hier ist keine Bewertung und keine Empfehlung.

## Für Autoren von Werkzeugen

Werkzeuge kommunizieren mit dem Kern über dieselbe benutzerbezogene Named Pipe wie das BlueCaster-Fenster. **[Integration (IPC)](integration)** beschreibt:

- das Protokoll,
- die für Werkzeuge gedachten Methoden,
- das RFCOMM-Passthrough und
- die Kompatibilitätsregeln (Feature-Prüfung, die Umbenennung der Pipe in 3.0.0).

{: .note }
Protokoll und Kern können sich zwischen Versionen noch ändern.
